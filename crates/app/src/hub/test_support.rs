use core::time::Duration;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use drakeflake_config::{Fleet, ProgramSource};
use drakeflake_exec::ExecError;
use drakeflake_exec::testing::ScriptedRunner;
use drakeflake_flake::{SystemKind, Target};
use drakeflake_fleet::Colmena;
use drakeflake_plan::{ManagedOption, ManagedState};
use drakeflake_render::OptionName;

use super::fleet::FleetMsg;
use super::{ConsoleMsg, Hub, SystemMsg, lock};

/// What a run told the Fleet page.
#[derive(Default)]
pub struct Told(Arc<Mutex<Vec<FleetMsg>>>);

impl Told {
    pub fn report(&self) -> Arc<dyn Fn(FleetMsg) + Send + Sync> {
        let messages = Arc::clone(&self.0);
        Arc::new(move |message| lock(&messages).push(message))
    }

    pub fn take(&self) -> Vec<FleetMsg> {
        core::mem::take(&mut *lock(&self.0))
    }
}

pub fn bool_option(input: &str) -> ManagedOption {
    ManagedOption {
        type_name: "bool".to_owned(),
        input: input.to_owned(),
        ..ManagedOption::default()
    }
}

pub fn bool_state(entries: &[(&str, &str)]) -> ManagedState {
    ManagedState {
        options: entries
            .iter()
            .map(|(name, input)| (OptionName::from(*name), bool_option(input)))
            .collect(),
        packages: BTreeSet::new(),
    }
}

pub fn hub_with(target: Option<Target>) -> Arc<Hub> {
    let hub = Arc::new(Hub::default());
    hub.session().update(|state| state.target = target);
    hub
}

pub fn local_target(dir: &Path) -> Target {
    Target {
        flake: dir.to_string_lossy().into_owned(),
        host: "box".into(),
        kind: SystemKind::NixOs,
    }
}

pub fn texts(args: &[OsString]) -> Vec<String> {
    args.iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect()
}

pub fn console_lines(hub: &Hub) -> Vec<String> {
    hub.mail
        .console
        .take()
        .into_iter()
        .flat_map(|message| match message {
            ConsoleMsg::Lines(lines) => lines,
            ConsoleMsg::Screen {
                session: _,
                changes: _,
            }
            | ConsoleMsg::Prompt(_) => Vec::new(),
        })
        .collect()
}

/// Panics after a few seconds, so a lost `Finished` fails the test instead of hanging it.
pub fn system_until_finished(hub: &Hub) -> Vec<SystemMsg> {
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut seen = Vec::new();

    loop {
        seen.extend(hub.mail.system.take());
        if seen.iter().any(|message| {
            matches!(
                message,
                SystemMsg::Finished {
                    outcome: _,
                    backup: _,
                    commit: _
                }
            )
        }) {
            return seen;
        }

        assert!(Instant::now() < deadline, "the operation never finished");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A hub whose programs come from the flake inputs, and where every program ends as cancelled.
pub fn cancelling_hub() -> Arc<Hub> {
    let (_runner, context) = ScriptedRunner::start(|_| Err(ExecError::Cancelled(None)));
    let hub = Arc::new(Hub::with_context(context));

    hub.session().set_fleet_settings(Fleet {
        colmena_source: ProgramSource::FlakeInput,
        nixos_anywhere_source: ProgramSource::FlakeInput,
        ..Fleet::default()
    });

    hub
}

/// The hive with the stub programs, which print recorded output and never reach a host.
pub fn fixture() -> PathBuf {
    PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/hiveflake"
    ))
}

pub fn stub() -> Colmena {
    Colmena::new(fixture().join("stub/colmena"))
}

/// The stub with a folder of its own, where alpha remembers which system it runs.
pub fn remembering_stub(dir: &Path) -> Colmena {
    let program = dir.join("colmena");
    let script = format!(
        "#!/bin/sh\nDRAKEFLAKE_SELFTEST_DIR='{}' exec '{}' \"$@\"\n",
        dir.display(),
        fixture().join("stub/colmena").display()
    );

    std::fs::write(&program, script).unwrap();
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .unwrap();
    Colmena::new(program)
}
