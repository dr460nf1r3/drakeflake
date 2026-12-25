use std::sync::Arc;

use drakeflake_exec::Context;
use drakeflake_flake::{Nix, Target, TypeCheck};
use drakeflake_plan::InputMode;
use drakeflake_render::{OptionName, PackageAttr};
use serde_json::Value;

use super::evaluation::{CheckJob, PackageRequest, ValueRequest};
use super::{ChangesMsg, CheckRequest, EvalError, Hub, OptionsMsg, PackagesMsg};
use crate::hub::evaluation::WORKER_IDLE;

pub fn request_check(owner: &Arc<Hub>, request: CheckRequest) {
    let generation = owner.session().generation();
    let Some(receiver) = owner.evaluation().checks().send_or_start(CheckJob {
        generation,
        request,
    }) else {
        return;
    };

    owner.spawn_persistent("checks", move |hub, job_nix| {
        loop {
            let Some(first) = hub.evaluation().checks().next(&receiver, WORKER_IDLE) else {
                return;
            };

            let nix = &job_nix.with_cancel(hub.session().scoped_token());
            let pending = core::iter::once(first).chain(receiver.try_iter());

            for job in newest_by_key(pending, |job| &job.request.setting) {
                let CheckJob {
                    generation: queued_generation,
                    request: queued,
                } = job;

                if !hub.is_current(queued_generation) {
                    continue;
                }

                if let Some(error) = expression_syntax_error(nix.context(), &queued.input) {
                    hub.mail.changes.post(ChangesMsg::Checked {
                        setting: queued.setting,
                        input: queued.input,
                        result: Ok(TypeCheck::Failed(error)),
                    });
                    continue;
                }

                let Some(target) = hub.target() else {
                    hub.mail.changes.post(ChangesMsg::Checked {
                        setting: queued.setting,
                        input: queued.input,
                        result: Err(EvalError::NoTarget),
                    });
                    continue;
                };

                log::debug!("type-checking {}", queued.setting);
                let option = &queued.setting.option;
                let result = drakeflake_flake::check_value(nix, &target, option, &queued.nix_value);

                if hub.is_current(queued_generation) {
                    hub.mail.changes.post(ChangesMsg::Checked {
                        setting: queued.setting,
                        input: queued.input,
                        result: result.map_err(EvalError::from),
                    });
                }
            }
        }
    });
}

pub fn request_package(owner: &Arc<Hub>, attr: PackageAttr) {
    let generation = owner.session().generation();
    let Some(receiver) = owner
        .evaluation()
        .packages()
        .send_or_start(PackageRequest { generation, attr })
    else {
        return;
    };

    owner.spawn_persistent("package", move |hub, job_nix| {
        loop {
            let Some(first) = hub.evaluation().packages().next(&receiver, WORKER_IDLE) else {
                return;
            };

            let nix = &job_nix.with_cancel(hub.session().scoped_token());
            let pending = core::iter::once(first).chain(receiver.try_iter());

            for request in newest_by_key(pending, |request| &request.attr) {
                if !hub.is_current(request.generation) {
                    continue;
                }

                let Some(target) = hub.target() else {
                    hub.mail.packages.post(PackagesMsg::Details {
                        attr: request.attr,
                        result: Err(EvalError::NoTarget),
                    });
                    continue;
                };

                log::debug!("reading the metadata of package {}", request.attr);
                let result = drakeflake_flake::package_meta(nix, &target, &request.attr);

                if hub.is_current(request.generation) {
                    hub.mail.packages.post(PackagesMsg::Details {
                        attr: request.attr,
                        result: result.map_err(EvalError::from),
                    });
                }
            }
        }
    });
}

pub fn request_value(owner: &Arc<Hub>, name: OptionName) {
    let generation = owner.session().generation();
    let epoch = owner.session().home_epoch();
    let Some(receiver) = owner.evaluation().values().send_or_start(ValueRequest {
        generation,
        epoch,
        name,
    }) else {
        return;
    };

    owner.spawn_persistent("values", move |hub, job_nix| {
        loop {
            let Some(first) = hub.evaluation().values().next(&receiver, WORKER_IDLE) else {
                return;
            };

            let nix = &job_nix.with_cancel(hub.session().scoped_token());
            let pending = core::iter::once(first).chain(receiver.try_iter());
            let requests: Vec<ValueRequest> = newest_by_key(pending, |request| &request.name)
                .into_iter()
                .filter(|request| hub.is_current(request.generation))
                .collect();

            let Some(current) = requests.first().map(|request| request.generation) else {
                continue;
            };

            let names: Vec<OptionName> = requests
                .iter()
                .map(|request| request.name.clone())
                .collect();

            let results = hub.target().map_or_else(
                || vec![Err(EvalError::NoTarget); names.len()],
                |target| evaluate_values(nix, &target, &names),
            );

            for (request, result) in requests.into_iter().zip(results) {
                if hub.is_current(current) {
                    hub.mail.post_home(OptionsMsg::HomeValue {
                        epoch: request.epoch,
                        name: request.name.clone(),
                        result: result.clone(),
                        generation: current,
                    });
                    hub.mail.post_options(OptionsMsg::Value {
                        name: request.name,
                        result,
                        generation: current,
                    });
                }
            }
        }
    });
}

fn expression_syntax_error(exec: &Context, key: &str) -> Option<String> {
    let prefix = format!("{}:", InputMode::Expression);
    let expression = key.strip_prefix(&prefix)?;

    drakeflake_file::check_expression(exec, expression)
        .err()
        .map(|error| error.to_string())
}

/// Keeps the last item per key, in the order the last ones arrived.
fn newest_by_key<T, K>(pending: impl IntoIterator<Item = T>, key: impl Fn(&T) -> &K) -> Vec<T>
where
    K: PartialEq,
{
    let mut latest: Vec<T> = Vec::new();
    for item in pending {
        let wanted = key(&item);
        latest.retain(|queued| key(queued) != wanted);
        latest.push(item);
    }

    latest
}

/// One result per name, in the order of `names`.
pub(super) fn evaluate_values(
    nix: &Nix,
    target: &Target,
    names: &[OptionName],
) -> Vec<Result<Value, EvalError>> {
    if names.len() > 1 {
        log::debug!("evaluating the values of {}", names.join(", "));

        match drakeflake_flake::eval_values(nix, target, names) {
            Ok(mut values) => {
                return names
                    .iter()
                    .map(|name| values.remove(name.as_str()).ok_or(EvalError::NotEvaluated))
                    .collect();
            }
            Err(error) => log::debug!("evaluating values together failed: {error}"),
        }
    }

    names
        .iter()
        .map(|name| {
            log::debug!("evaluating the value of {name}");
            drakeflake_flake::eval_value(nix, target, name).map_err(EvalError::from)
        })
        .collect()
}

#[cfg(test)]
mod tests;
