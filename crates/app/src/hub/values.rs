use drakeflake_exec::Context;
use drakeflake_flake::{Nix, Target, TypeCheck};
use drakeflake_render::{OptionName, PackageAttr};
use drakeflake_state::InputMode;
use serde_json::Value;

use super::explain::{self, Explained, Surroundings};
use super::ids::HomeEpoch;
use super::job::Job;
use super::{ChangesMsg, CheckRequest, EvalError, OptionsMsg, PackagesMsg};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueRequest {
    pub epoch: HomeEpoch,
    pub name: OptionName,
}

pub fn answer_checks(job: &Job, asked: Vec<CheckRequest>) {
    for request in newest_by_key(asked, |request| &request.setting) {
        let result = check(job, &request);
        let explained = explain_check(job, &result);

        job.post(|mail| {
            mail.changes.post(ChangesMsg::Checked {
                setting: request.setting,
                input: request.input,
                result,
                explained,
            });
        });
    }
}

fn explain_check(job: &Job, result: &Result<TypeCheck, EvalError>) -> Option<Box<Explained>> {
    let output = match result {
        Ok(TypeCheck::Failed(text)) => text,
        Err(EvalError::Flake(error)) => error.output()?,
        Ok(TypeCheck::Valid | TypeCheck::Invalid(_) | TypeCheck::Unknown)
        | Err(EvalError::NoTarget | EvalError::NotEvaluated) => return None,
    };

    let dir = job.target.as_ref()?.local_dir();
    let around = Surroundings::new(job.hub.session(), job.nix.context(), dir);

    explain::of_check(output, &around)
}

fn check(job: &Job, request: &CheckRequest) -> Result<TypeCheck, EvalError> {
    if let Some(error) = expression_syntax_error(job.nix.context(), &request.input) {
        return Ok(TypeCheck::Failed(error));
    }

    let target = job.target.as_ref().ok_or(EvalError::NoTarget)?;
    log::debug!("type-checking {}", request.setting);

    drakeflake_flake::check_value(
        &job.nix,
        target,
        &request.setting.option,
        &request.nix_value,
    )
    .map_err(EvalError::from)
}

pub fn answer_packages(job: &Job, asked: Vec<PackageAttr>) {
    for attr in newest_by_key(asked, |attr| attr) {
        let result = job
            .target
            .as_ref()
            .ok_or(EvalError::NoTarget)
            .and_then(|target| {
                log::debug!("reading the metadata of package {attr}");
                drakeflake_flake::package_meta(&job.nix, target, &attr).map_err(EvalError::from)
            });

        job.post(|mail| mail.packages.post(PackagesMsg::Details { attr, result }));
    }
}

pub fn answer_values(job: &Job, asked: Vec<ValueRequest>) {
    let requests = newest_by_key(asked, |request| &request.name);
    let names: Vec<OptionName> = requests
        .iter()
        .map(|request| request.name.clone())
        .collect();

    let results = job.target.as_ref().map_or_else(
        || vec![Err(EvalError::NoTarget); names.len()],
        |target| evaluate_values(&job.nix, target, &names),
    );

    let generation = job.generation;

    for (ValueRequest { epoch, name }, result) in requests.into_iter().zip(results) {
        job.post(|mail| {
            mail.post_home(OptionsMsg::HomeValue {
                epoch,
                name: name.clone(),
                result: result.clone(),
                generation,
            });
            mail.post_options(OptionsMsg::Value {
                name,
                result,
                generation,
            });
        });
    }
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
