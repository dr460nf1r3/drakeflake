//! Whether the hosts can import modules of an input from the generated file.

use std::path::Path;

use drakeflake_file::module_expression;
use drakeflake_flake::{
    FlakeError, ModuleArgs, Nix, SystemKind, Target, list_hosts, lists_file, module_args,
};
use drakeflake_render::HostName;
use drakeflake_state::{FlakeModule, ModuleOutput};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Refusal {
    pub reason: Reason,
    pub host: HostName,
    /// The imports to paste into a file that gets `inputs`.
    pub lines: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    /// Its modules do not get `inputs`.
    NoInputs,
    NoHomeManager,
    /// It is a Mac and the module is for NixOS, or the other way around.
    OtherSystem,
    /// It does not evaluate, so nobody knows whether it imports the generated file.
    Unknown,
}

/// The first host with the generated file where the modules would break the configuration.
pub fn refusal(
    nix: &Nix,
    target: &Target,
    entry: Option<&Path>,
    modules: &[FlakeModule],
) -> Option<Refusal> {
    let refused = |host: HostName, reason: Reason| Refusal {
        reason,
        host,
        lines: import_lines(target.kind, modules),
    };

    let unknown = |host: &HostName, error: &FlakeError| {
        log::warn!("cannot check the modules of {host}: {error}");
        Some(refused(host.clone(), Reason::Unknown))
    };

    let hosts = match list_hosts(nix, &target.flake).map(|list| list.hosts) {
        Ok(hosts) => hosts,
        Err(error) => return unknown(&target.host, &error),
    };

    hosts.into_iter().find_map(|host| {
        let asked = Target {
            flake: target.flake.clone(),
            host: host.name.clone(),
            kind: host.kind,
        };

        let loaded = asked == *target;

        match module_args(nix, &asked) {
            Ok(args) if loaded || entry.is_some_and(|entry| lists_file(&args.files, entry)) => {
                reason(host.kind, &args, modules).map(|reason| refused(host.name, reason))
            }
            Ok(_) => None,
            Err(error) => unknown(&host.name, &error),
        }
    })
}

fn import_lines(system: SystemKind, modules: &[FlakeModule]) -> String {
    let lines: Vec<String> = modules
        .iter()
        .map(|module| {
            let module_path = module_expression(module);

            if module.kind().is_home() && system != SystemKind::Home {
                format!("home-manager.sharedModules = [ {module_path} ];")
            } else {
                format!("imports = [ {module_path} ];")
            }
        })
        .collect();

    lines.join("\n")
}

fn reason(system: SystemKind, args: &ModuleArgs, modules: &[FlakeModule]) -> Option<Reason> {
    let other_system = modules.iter().any(|module| match module.kind() {
        ModuleOutput::NixosModules => system != SystemKind::NixOs,
        ModuleOutput::DarwinModules => system != SystemKind::Darwin,
        ModuleOutput::HomeModules | ModuleOutput::HomeManagerModules => false,
    });

    if other_system {
        Some(Reason::OtherSystem)
    } else if !args.takes_inputs {
        Some(Reason::NoInputs)
    } else if system != SystemKind::Home
        && !args.has_home_manager
        && modules.iter().any(|module| module.kind().is_home())
    {
        Some(Reason::NoHomeManager)
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
