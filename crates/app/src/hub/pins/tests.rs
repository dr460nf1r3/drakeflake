use core::time::Duration;

use drakeflake_exec::testing::{Call, ScriptedRunner, success};
use drakeflake_exec::{Captured, ExecError};
use drakeflake_pins::Cpu;

use super::*;
use crate::hub::test_support::local_target;

const WAIT: Duration = Duration::from_secs(10);
const OLD: &str = "1111111111111111111111111111111111111111";
const NEW: &str = "2222222222222222222222222222222222222222";
const HASH: &str = "sha256-xjuiIqhOLyxfK163UxnnctDbedzKKRkDQzD9FY74Fig=";

type Reply = Result<Captured, ExecError>;

fn unstable() -> Origin {
    Origin::Channel("nixos-unstable".parse().unwrap())
}

fn pin(rev: &str) -> Pin {
    Pin {
        rev: rev.parse().unwrap(),
        hash: HASH.parse().unwrap(),
        date: 1_797_958_500,
    }
}

fn state(rev: &str) -> ManagedState {
    ManagedState {
        pinned: [("hello".into(), PinnedPackage::new(unstable(), ""))].into(),
        sources: [(unstable(), pin(rev))].into(),
        ..ManagedState::default()
    }
}

/// Answers for the newest commit, the download into `store` and the versions.
fn upstream(rev: &str, store: &Path, versions: &str) -> impl Fn(&Call) -> Reply + use<> {
    let (rev, versions) = (rev.to_owned(), versions.to_owned());
    let store = store.to_path_buf();

    move |call| {
        Ok(success(&if call.has_arg("ls-remote") {
            format!("{rev}\trefs/heads/nixos-unstable\n{rev}\trefs/heads/master\n")
        } else if call.has_arg("prefetch") {
            serde_json::json!({
                "hash": HASH,
                "locked": {"lastModified": 1_797_958_500_i64},
                "storePath": store,
            })
            .to_string()
        } else {
            versions.clone()
        }))
    }
}

fn hub(
    dir: &Path,
    plan: ManagedState,
    script: impl Fn(&Call) -> Reply + Send + Sync + 'static,
) -> (Arc<ScriptedRunner>, Arc<Hub>) {
    let (runner, context) = ScriptedRunner::start(script);
    let hub = Arc::new(Hub::with_context(context));

    hub.session()
        .update(|state| state.target = Some(local_target(dir)));
    hub.set_staged_plan(plan);

    (runner, hub)
}

fn answer(hub: &Hub) -> PinsMsg {
    hub.mail.pins.wait_take(WAIT).pop().unwrap()
}

#[test]
fn a_new_source_is_downloaded_and_a_used_one_keeps_its_revision() {
    let dir = tempfile::tempdir().unwrap();
    let script = || upstream(NEW, dir.path(), r#"{"jq":"1.8.1"}"#);

    for (plan, rev, downloads) in [
        (ManagedState::default(), NEW, 1_usize),
        (state(OLD), OLD, 0),
    ] {
        let (runner, hub) = hub(dir.path(), plan, script());
        look_up(&hub, "jq".into(), unstable());

        let PinsMsg::Found(Ok(found)) = answer(&hub) else {
            panic!("the package was not found");
        };

        let prefetched = runner
            .calls()
            .iter()
            .filter(|call| call.has_arg("prefetch"))
            .count();

        assert_eq!(found.version, "1.8.1");
        assert_eq!(found.pin, pin(rev));
        assert_eq!(prefetched, downloads);
    }
}

#[test]
fn an_update_stages_only_a_newer_commit() {
    let dir = tempfile::tempdir().unwrap();
    let script = || upstream(NEW, dir.path(), r#"{"hello":"2.12.3"}"#);

    let (_, current) = hub(dir.path(), state(NEW), script());
    update(&current, unstable());

    assert!(matches!(
        answer(&current),
        PinsMsg::Updated(_, Ok(Update::Current))
    ));
    assert!(current.mail.changes.take().is_empty());

    let (_, older) = hub(dir.path(), state(OLD), script());
    update(&older, unstable());

    assert!(matches!(
        answer(&older),
        PinsMsg::Updated(_, Ok(Update::Staged))
    ));
    assert!(matches!(
        older.mail.changes.take().as_slice(),
        [ChangesMsg::Pinned(Pinned::Update(_, staged))] if *staged == pin(NEW)
    ));
}

#[test]
fn an_update_that_loses_a_package_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let script = upstream(NEW, dir.path(), r#"{"hello":null}"#);
    let (_, hub) = hub(dir.path(), state(OLD), script);

    update(&hub, unstable());

    assert!(matches!(
        answer(&hub),
        PinsMsg::Updated(_, Err(PinsError::NoPackage(_, _)))
    ));
    assert!(hub.mail.changes.take().is_empty());
}

#[test]
fn a_module_that_moved_away_stops_the_update() {
    let dir = tempfile::tempdir().unwrap();
    let plan = ManagedState {
        modules: ["lenovo/thinkpad/t480".parse().unwrap()].into(),
        sources: [(Origin::Hardware, pin(OLD))].into(),
        ..ManagedState::default()
    };

    let (_, hub) = hub(dir.path(), plan, upstream(NEW, dir.path(), "{}"));
    update(&hub, Origin::Hardware);

    assert!(matches!(
        answer(&hub),
        PinsMsg::Updated(_, Err(PinsError::NoModule(_)))
    ));
}

#[test]
fn the_fitting_modules_come_with_their_revision() {
    let dir = tempfile::tempdir().unwrap();
    let list = "{\n  lenovo-thinkpad-t480 = import ./lenovo/thinkpad/t480;\n  lenovo-thinkpad-t490 = import ./lenovo/thinkpad/t490;\n}\n";
    std::fs::write(dir.path().join("flake.nix"), list).unwrap();

    let machine = Machine {
        vendor: "LENOVO".to_owned(),
        model: "ThinkPad T480".to_owned(),
        board: String::new(),
        cpu: Some(Cpu::Intel),
    };

    let script = upstream(NEW, dir.path(), "{}");
    let (_, hub) = hub(dir.path(), ManagedState::default(), script);
    find_modules(&hub, machine);

    let PinsMsg::Modules(Ok((found, modules))) = answer(&hub) else {
        panic!("the modules were not read");
    };

    assert_eq!(found, pin(NEW));
    assert_eq!(modules.len(), 1);
    assert_eq!(modules[0].name, "lenovo-thinkpad-t480");
}

#[test]
fn the_history_names_the_source_of_a_package() {
    assert_eq!(
        taken(&state(OLD)),
        ["package hello from nixos-unstable".to_owned()].into()
    );
    assert_eq!(
        moved(&state(OLD), &state(NEW)).collect::<Vec<_>>(),
        [("nixos-unstable".to_owned(), "1111111", "2222222")]
    );
}

#[test]
fn a_module_of_an_input_is_named_with_its_input() {
    let state = ManagedState {
        flake_modules: ["sops-nix:nixosModules:sops".parse().unwrap()].into(),
        ..ManagedState::default()
    };

    assert_eq!(
        taken(&state),
        ["module nixosModules.sops of sops-nix".to_owned()].into()
    );
}
