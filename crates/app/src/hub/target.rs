use std::sync::Arc;

use drakeflake_flake::{FlakeError, Nix, SystemKind, Target, local_flake_dir, same_flake};
use drakeflake_git::{FileState, file_state};

use super::explain::{self, Surroundings};
use super::host_list::{hosts_of, last_known};
use super::ids::LoadGeneration;
use super::impact::{self, ImpactMsg};
use super::scans::generations_of;
use super::services::Services;
use super::{
    CacheUse, Capabilities, ChangesMsg, GenerationsMsg, Hub, ManagedError, SystemMsg, TargetInfo,
    Warning, WarningId, home_place, import, unapplied,
};

#[derive(Debug, Clone, Copy)]
pub(super) struct Requested<'a> {
    pub flake: &'a str,
    pub preferred_host: Option<&'a str>,
    pub preferred_kind: Option<SystemKind>,
    pub cache_use: CacheUse,
}

pub(super) fn is_same_system(
    current: Option<&Target>,
    flake: &str,
    host: Option<&str>,
    kind: Option<SystemKind>,
) -> bool {
    current.is_some_and(|target| {
        same_flake(&target.flake, flake)
            && host.is_some_and(|host| host == target.host)
            && kind.is_none_or(|kind| kind == target.kind)
    })
}

pub(super) fn resolve(
    services: Services<'_>,
    nix: &Nix,
    generation: LoadGeneration,
    asked: Requested<'_>,
) -> Option<Target> {
    let Requested {
        flake: requested,
        preferred_host: preferred,
        preferred_kind: kind,
        cache_use,
    } = asked;

    let flake = drakeflake_flake::normalize_flake(requested);

    let is_same = same_flake(requested, &flake);

    if !is_same {
        services.console.warn(format!(
            "{requested} contains no flake.nix. Using the enclosing flake {flake}"
        ));
    }

    if is_same && requested.trim().starts_with("path:") && !flake.starts_with("path:") {
        services.console.log(format!(
            "{requested} is in a git repository. It is opened as {flake}, so files that git does not know stay out of the Nix store."
        ));
    }

    if flake.starts_with('/') && !std::path::Path::new(&flake).exists() {
        let error = format!("The flake folder {flake} does not exist.");
        post_target_error(services, generation, flake, Vec::new(), error);
        return None;
    }

    let hosts = hosts_of(services, nix, &flake, cache_use);

    if !services.session.is_current(generation) {
        log::debug!("load generation {generation} superseded while listing hosts");
        return None;
    }

    let (host, hosts) = match hosts {
        Ok(list) => (choose_listed(nix.context(), &list, preferred, kind), list),
        Err(error) => (
            fallback_host(services, &flake, error, preferred, kind),
            Vec::new(),
        ),
    };

    let host = match host {
        Ok(host) => host,
        Err(error) => {
            log::error!("no usable host in {flake}: {error}");
            explain_failed(services, nix, generation, &flake, &error);
            post_target_error(services, generation, flake, hosts, error.to_string());
            return None;
        }
    };

    let target = Target {
        flake,
        host: host.name,
        kind: host.kind,
    };

    let place = home_place::find(services, nix, &target, cache_use);

    if !services
        .session
        .store_target_if_current(generation, &target, place)
    {
        log::debug!("load generation {generation} superseded before the target was set");
        return None;
    }

    announce(services, nix, generation, &target, hosts);
    Some(target)
}

fn post_target_error(
    services: Services<'_>,
    generation: LoadGeneration,
    flake: String,
    hosts: Vec<drakeflake_flake::Host>,
    error: String,
) {
    services.session.post_if_current(generation, || {
        services.mail.system.post(SystemMsg::TargetError {
            generation,
            flake,
            hosts,
            error,
        });
    });
}

fn explain_failed(
    services: Services<'_>,
    nix: &Nix,
    generation: LoadGeneration,
    flake: &str,
    error: &FlakeError,
) {
    let dir = local_flake_dir(flake);
    let around = Surroundings::new(services.session, nix.context(), dir);

    if let Some(message) = explain::of_load(error.output(), &around) {
        services
            .session
            .post_if_current(generation, || services.mail.console.post(message));
    }
}

pub fn set_managed(
    hub: &Arc<Hub>,
    managed_setting: Option<String>,
    hosts: Vec<drakeflake_flake::Host>,
) {
    hub.session().set_managed_setting(managed_setting);

    hub.spawn_background("managed", move |hub, nix| {
        let (generation, target) = hub
            .session()
            .read(|state| (state.generation, state.target.clone()));

        if let Some(target) = target {
            announce(hub.services(), nix, generation, &target, hosts);
            import::confirm(hub.services(), nix, generation, &target);
        } else {
            log::warn!("output path changed while no system is loaded");
        }
    });
}

fn announce(
    services: Services<'_>,
    nix: &Nix,
    generation: LoadGeneration,
    target: &Target,
    hosts: Vec<drakeflake_flake::Host>,
) {
    let epoch = services.session.read(|state| state.output_epoch);
    let managed = services.session.managed_file();
    match &managed {
        Ok(path) => log::info!(
            "target {}#{}, managed file {}",
            target.flake,
            target.host,
            path.display()
        ),
        Err(error) => log::warn!(
            "target {}#{} has no managed file: {error}",
            target.flake,
            target.host
        ),
    }

    let info = TargetInfo {
        generation,
        flake: target.flake.clone(),
        host: target.host.clone(),
        kind: target.kind,
        hosts,
        managed_path: managed.as_ref().ok().cloned(),
        home_place: services.session.home_place(),
    };

    let state = managed.map_err(ManagedError::File).and_then(|path| {
        services
            .session
            .load_managed(&path)
            .map_err(ManagedError::State)
    });

    let here = impact::is_here(nix, target);
    let unapplied = unapplied::attempt(services, target);
    let generations = generations_of(
        Capabilities::selected(services.session),
        unapplied::is_here(nix, target),
    );

    services.session.post_if_output_is(generation, epoch, || {
        services.mail.system.post(SystemMsg::Target(info));
        services.mail.system.post(SystemMsg::Unapplied(unapplied));
        services
            .mail
            .generations
            .post(GenerationsMsg::Loaded(generations));
        services
            .mail
            .changes
            .post(ChangesMsg::Impact(ImpactMsg::Here(here)));
        services.mail.changes.post(ChangesMsg::Managed(state));
    });

    check(services, nix, generation, target);
}

fn choose_listed(
    context: &drakeflake_exec::Context,
    list: &[drakeflake_flake::Host],
    preferred: Option<&str>,
    kind: Option<SystemKind>,
) -> Result<drakeflake_flake::Host, FlakeError> {
    log::debug!("hosts {list:?}, preferred {preferred:?} {kind:?}");
    drakeflake_flake::find_host(context, list, preferred, kind)
}

/// A guessed kind could save the settings of a system into a home, so only a host of the last list is tried.
fn fallback_host(
    services: Services<'_>,
    flake: &str,
    error: FlakeError,
    preferred: Option<&str>,
    kind: Option<SystemKind>,
) -> Result<drakeflake_flake::Host, FlakeError> {
    let host = preferred.and_then(|name| last_known(services, flake, name, kind));

    let Some(host) = host else {
        return Err(error);
    };

    services.console.warn(format!(
        "Could not list hosts ({error}). Trying \"{}\"",
        host.name
    ));
    Ok(host)
}

pub(super) fn check(
    services: Services<'_>,
    nix: &Nix,
    generation: LoadGeneration,
    target: &Target,
) {
    let mut warnings = Vec::new();
    let epoch = services.session.read(|state| state.output_epoch);
    let managed = services.session.managed_file();

    match (target.local_dir(), &managed) {
        (_, Err(error)) => warnings.push(Warning {
            id: WarningId::Output,
            text: format!("{error}. Changes cannot be saved."),
        }),
        (None, Ok(_)) => warnings.push(Warning {
            id: WarningId::Remote,
            text: "This flake is not a local directory, so it cannot import the generated file. Point Settings at a local checkout.".to_owned(),
        }),
        (Some(dir), Ok(_)) if !dir.is_dir() => warnings.push(Warning {
            id: WarningId::Missing,
            text: format!("{} does not exist.", dir.display()),
        }),
        (Some(dir), Ok(file)) => {
            let name = file.file_name().map_or_else(
                || file.display().to_string(),
                |name| name.to_string_lossy().into_owned(),
            );

            if drakeflake_file::is_inside(&dir, file) {
                if !import::known(services.session, &dir, file) {
                    warnings.push(Warning {
                        id: WarningId::NotImported,
                        text: format!(
                            "Your configuration does not import {name} yet. Add it (e.g. ./{}) to the imports of host \"{}\", otherwise applied changes have no effect.",
                            file.strip_prefix(&dir).unwrap_or(file).display(),
                            target.host
                        ),
                    });
                }
            } else {
                warnings.push(Warning {
                    id: WarningId::Outside,
                    text: format!(
                        "{} is outside the flake ({}). Flakes can only import files inside their own directory, so the generated settings will not be used unless you evaluate impurely.",
                        file.display(),
                        dir.display()
                    ),
                });
            }

            if file.exists() && file_state(nix.context(), file) == FileState::Untracked {
                warnings.push(Warning {
                    id: WarningId::Untracked,
                    text: format!("{name} is not tracked by git, so the flake cannot see it."),
                });
            }
        }
    }

    services.session.post_if_output_is(generation, epoch, || {
        services.mail.system.post(SystemMsg::Warnings(warnings));
    });
}

#[cfg(test)]
mod tests;
