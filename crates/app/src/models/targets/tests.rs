mod recorded;

use core::time::Duration;

use drakeflake_flake::{SystemKind, Target};

use super::*;
use crate::hub::test_support::hub_with;
use crate::models::config::SaveTo;
use crate::startup::Overrides;

struct Fixture {
    model: TargetsModel,
    _dir: tempfile::TempDir,
}

fn fixture(hub: Arc<Hub>) -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let config = SavedConfig::new(
        Arc::clone(&hub),
        drakeflake_config::Config::default(),
        Overrides::default(),
        SaveTo::File(dir.path().join("config.toml")),
    );

    Fixture {
        model: TargetsModel::new(hub, Arc::default(), Rc::new(config)),
        _dir: dir,
    }
}

fn fields(name: &str, flake: &str, host: &str) -> Value {
    json!({ "name": name, "flake": flake, "host": host, "managed": "" })
}

fn notes(model: &TargetsModel) -> usize {
    model.relay.system.take().len()
}

#[test]
fn a_switch_is_saved_and_loads_the_target() {
    let Fixture { model, _dir } = fixture(Arc::default());

    assert_eq!(model.add(fields("Lab", " /srv/lab ", "alpha")), "");
    assert_eq!(notes(&model), 0, "adding must not load anything");
    assert_eq!(model.hub.mail().targets.take().len(), 1);

    assert_eq!(model.switch_to("Lab".to_owned()), "");
    assert_eq!(notes(&model), 1);
    assert_eq!(model.active(), "Lab");
    assert_eq!(model.targets()[1]["flake"], "/srv/lab");
    assert_eq!(model.targets()[1]["active"], true);
    assert_ne!(model.switch_to("Gone".to_owned()), "");
    assert_eq!(notes(&model), 0);
}

#[test]
fn bad_fields_are_refused_with_the_reason() {
    let Fixture { model, _dir } = fixture(Arc::default());

    for (entry, expected) in [
        (fields("", "/srv/lab", ""), "needs a name"),
        (fields("Lab", " ", ""), "flake path is empty"),
        (fields("Lab", "/srv/lab", "bad host!"), "Unsupported host"),
    ] {
        let error = model.add(entry);
        assert!(error.contains(expected), "{error}");
    }

    assert_eq!(model.targets().as_array().unwrap().len(), 1);
}

#[test]
fn only_a_changed_flake_of_the_loaded_target_loads_again() {
    let Fixture { model, _dir } = fixture(Arc::default());
    let old = model.active();
    let flake = model.targets()[0]["flake"].as_str().unwrap().to_owned();

    assert_eq!(model.edit(old, fields("Mine", &flake, "")), "");
    assert_eq!((notes(&model), model.active().as_str()), (0, "Mine"));

    assert_eq!(
        model.edit("Mine".to_owned(), fields("Mine", "/srv/new", "")),
        ""
    );
    assert_eq!(notes(&model), 1);

    model.add(fields("Lab", "/srv/lab", ""));
    model.edit("Lab".to_owned(), fields("Lab", "/srv/lab2", ""));
    assert_eq!(notes(&model), 0);
}

#[test]
fn an_edit_keeps_the_kind_of_the_same_host() {
    let Fixture { model, _dir } = fixture(Arc::default());
    let kind = || {
        model
            .config
            .read(|config| config.targets.find("Lab").unwrap().nix.kind.clone())
    };

    model.add(fields("Lab", "/srv/lab", "alice"));
    model.config.update(|config| {
        config.targets.select("Lab").unwrap();
        config.targets.set_active_nix(Nix {
            flake_path: "/srv/lab".to_owned(),
            host: Some("alice".into()),
            kind: Some("home".to_owned()),
            managed_path: None,
        });
    });

    assert_eq!(
        model.edit("Lab".to_owned(), fields("Lab", "/srv/lab", "alice")),
        ""
    );
    assert_eq!(kind().as_deref(), Some("home"));
    assert_eq!(notes(&model), 0, "nothing changed");

    model.edit("Lab".to_owned(), fields("Lab", "/srv/lab", "box"));
    assert_eq!(kind(), None);
}

#[test]
fn removing_a_target_removes_its_cache_unless_another_one_uses_it() {
    let hub = hub_with(None);
    let Fixture { model, _dir } = fixture(Arc::clone(&hub));
    let target = Target {
        flake: "/srv/lab".to_owned(),
        host: "alpha".into(),
        kind: SystemKind::NixOs,
    };

    let cache = hub.cache_of(&target);
    assert!(cache.store_home_users(&[]));

    model.add(fields("Lab", "/srv/lab", "alpha"));
    model.add(fields("Twin", "/srv/lab", "alpha"));

    assert_eq!(model.remove("Twin".to_owned()), "");

    // drakeflake-lint: allow(tests-do-not-sleep) Long enough for a job that would delete the cache.
    std::thread::sleep(Duration::from_millis(100));
    assert!(cache.home_users().is_some());

    assert_eq!(model.remove("Lab".to_owned()), "");
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while cache.home_users().is_some() {
        assert!(std::time::Instant::now() < deadline, "the cache is kept");
        std::thread::sleep(Duration::from_millis(10));
    }

    assert_ne!(model.remove(model.active()), "");
}

#[test]
fn a_request_opens_only_saved_targets() {
    let Fixture { model, _dir } = fixture(Arc::default());
    model.add(fields("Lab", "/srv/lab", ""));

    let wanted = |target: Option<&str>| {
        model.wanted(OpenRequest {
            section: Some(Section::Fleet),
            target: target.map(str::to_owned),
            ..OpenRequest::default()
        })
    };

    assert_eq!(wanted(None), Some(("fleet".to_owned(), String::new())));
    assert_eq!(
        wanted(Some("Lab")),
        Some(("fleet".to_owned(), "Lab".to_owned()))
    );
    assert_eq!(wanted(Some("Gone")), None);
}
