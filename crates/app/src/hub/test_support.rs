use core::fmt::Debug;
use core::str::FromStr;
use core::time::Duration;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, Weak};
use std::time::Instant;

use drakeflake_config::{Fleet, ProgramSource};
use drakeflake_evaluate::{Cache, Fresh};
use drakeflake_exec::testing::{Call, ScriptedRunner};
use drakeflake_exec::{Captured, ExecError};
use drakeflake_flake::{OptionSource, SystemKind, Target};
use drakeflake_fleet::Colmena;
use drakeflake_render::OptionName;
use drakeflake_state::{ManagedOption, ManagedState};
use drakeflake_store::{OptionIndex, PackageIndex, ValueSnapshot};

use super::fleet::{FleetMsg, Reload};
use super::operations::{Operation, Outcome};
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
        ..ManagedState::default()
    }
}

pub fn fresh<T>(text: &str) -> Fresh<T>
where
    T: FromStr<Err: Debug>,
{
    text.parse().unwrap()
}

/// Every answer that a current cache needs, all of them empty.
pub fn complete_cache(cache: &Cache) {
    let tree = OptionSource::System;

    assert!(cache.store_installed(&[]));
    assert!(cache.store_values::<ValueSnapshot>(&tree, &fresh("{}")));
    assert!(cache.store_packages::<PackageIndex>(&fresh("{}")).saved);
    assert!(
        cache
            .store_options::<OptionIndex>(&tree, &fresh("{}"), None)
            .saved
    );
}

pub fn hub_with(target: Option<Target>) -> Arc<Hub> {
    let hub = Arc::new(Hub::default());
    set_target(&hub, target);
    hub
}

/// A hub that loads a flake while its first program runs.
pub fn reloading_hub(
    target: Target,
    reload: Reload,
    answer: impl Fn(&Call) -> Result<Captured, ExecError> + Send + Sync + 'static,
) -> Arc<Hub> {
    let owner = Arc::new(Mutex::new(Weak::<Hub>::new()));
    let waiting = Arc::clone(&owner);

    let (_, context) = ScriptedRunner::start(move |call| {
        let hub = core::mem::take(&mut *lock(&waiting)).upgrade();

        if let Some(hub) = hub {
            hub.session()
                .begin_load(None, |_| reload == Reload::SameFlake);
        }

        answer(call)
    });

    let hub = Arc::new(Hub::with_context(context));
    set_target(&hub, Some(target));
    *lock(&owner) = Arc::downgrade(&hub);
    hub
}

/// Waits for the background jobs of a hub that nobody else holds.
pub fn wait_until_idle(hub: &Arc<Hub>) {
    let end = Instant::now() + Duration::from_secs(10);

    while Arc::strong_count(hub) > 1 {
        assert!(Instant::now() < end, "a job never ended");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A hub whose operation slot is taken until the sender is dropped.
pub fn occupied_hub() -> (Arc<Hub>, Sender<()>) {
    let hub = Arc::new(Hub::default());
    let (release, released) = channel::<()>();

    hub.spawn_exclusive(Operation::TrackInGit, move |_| {
        _ = released.recv();
        Outcome::Succeeded
    })
    .unwrap();

    (hub, release)
}

pub fn set_target(hub: &Hub, target: Option<Target>) {
    hub.session().update(|state| state.target = target);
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
            ConsoleMsg::Error(line) => vec![line],
            ConsoleMsg::Screen {
                session: _,
                changes: _,
            }
            | ConsoleMsg::Prompt(_)
            | ConsoleMsg::HomeConflict(_)
            | ConsoleMsg::Explain(_) => Vec::new(),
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

/// Whether this process has a state folder of its own. If not, it runs `test` again in one that has,
/// since backups of a test do not belong in the state folder of the user.
pub fn has_own_state(test: &str) -> bool {
    const MARKER: &str = "DRAKEFLAKE_TEST_OWN_STATE";

    if std::env::var_os(MARKER).is_some() {
        return true;
    }

    let state = tempfile::tempdir().unwrap();
    let (_, name) = test.split_once("::").unwrap();
    let run = std::process::Command::new(std::env::current_exe().unwrap())
        .args([name, "--exact", "--nocapture"])
        .env(MARKER, "1")
        .env("XDG_STATE_HOME", state.path())
        .output()
        .unwrap();

    let shown = String::from_utf8_lossy(&run.stdout);
    let errors = String::from_utf8_lossy(&run.stderr);
    assert!(
        run.status.success() && shown.contains("1 passed"),
        "{name}:\n{shown}\n{errors}"
    );
    false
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

/// The names a QML script has a `case` for.
pub fn script_cases(script: &str) -> BTreeSet<&str> {
    script
        .lines()
        .filter_map(|line| line.trim().strip_prefix("case \"")?.strip_suffix("\":"))
        .collect()
}
