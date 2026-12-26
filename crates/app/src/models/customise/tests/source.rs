use drakeflake_customise::{FetchedSource, PatchPull};
use drakeflake_pulls::PullState;
use drakeflake_state::{ManagedState, SourceChange};

use super::*;
use crate::hub::customise::Standings;

const HASH: &str = "sha256-m3Rndw0rnTBLhs15KqokzIOWuYl6aoPqEu2MHWpXRCs=";

fn change() -> SourceChange {
    serde_json::from_value(json!({
        "version": "1.1",
        "from": {"github": {"repo": "own/tool", "at": {"tag": "v1.1"}}},
        "hash": HASH,
    }))
    .unwrap()
}

pub fn from_github() -> CustomiseModel {
    opened(loaded_from(
        "tool",
        &json!({
            "name": "tool-1.0", "owner": "own", "repo": "tool", "at": "v1.0",
            "plain": true, "hashed": [], "patches": ["paths.patch"],
        }),
    ))
}

pub fn refused(attr: &str) -> CustomiseModel {
    opened(loaded_from(
        attr,
        &json!({
            "name": "tool-1.0", "owner": "own", "repo": "tool", "at": "v1.0",
            "plain": true, "hashed": ["cargoDeps"], "patches": [],
        }),
    ))
}

pub fn from_pull(repo: &str, number: u32) -> FoundPatch {
    FoundPatch {
        patch: patch("tool-7.patch"),
        pull: Some(PatchPull {
            repo: repo.parse().unwrap(),
            number,
            title: "Fix the paths".to_owned(),
            state: PullState::Open,
        }),
    }
}

pub fn fetch_source(model: &mut CustomiseModel, bytes: Option<u64>) {
    let found = FetchedSource {
        change: change(),
        bytes,
    };

    let reply = model.request.pretend(Job::Source, Ok(found));
    model.handle(CustomiseMsg::Source(reply));
}

/// The generated file holds a version that nixpkgs has too.
pub fn catch_up(model: &mut CustomiseModel) {
    let custom = Customisation {
        source: Some(change()),
        dropped_patches: ["paths.patch".to_owned()].into(),
        skip_tests: true,
        ..Customisation::default()
    };

    model.hub.set_staged_plan(ManagedState {
        customised: [("python3Packages.tool".into(), custom)].into(),
        ..ManagedState::default()
    });

    model.handle(CustomiseMsg::Standings(Standings {
        caught_up: [
            ("python3Packages.tool".into(), "1.2".to_owned()),
            ("other".into(), "2".to_owned()),
        ]
        .into(),
        ..Standings::default()
    }));
}

#[test]
fn a_fetched_version_is_a_change_that_is_not_checked() {
    let mut model = from_github();
    assert_eq!(model.info()["upstream"]["repo"], "own/tool");
    assert_eq!(model.info()["upstream"]["refusal"], Value::Null);

    model.checked = true;
    fetch_source(&mut model, Some(4096));
    model.refresh();

    let source = &model.draft()["source"];
    assert_eq!(source["version"], "1.1");
    assert_eq!(source["hash"], HASH);
    assert_eq!(source["bytes"], 4096_i32);
    assert!(model.changed() && !model.checked());

    model.keep_patch("paths.patch".to_owned(), false);
    assert_eq!(model.draft()["dropped"], json!(["paths.patch"]));
    model.keep_patch("paths.patch".to_owned(), true);
    model.drop_version();
    assert!(!model.changed());
}

#[test]
fn a_package_with_a_second_hash_asks_for_nothing() {
    let mut model = refused("tool");
    let refusal = &model.info()["upstream"]["refusal"];
    assert_eq!(
        refusal,
        &json!({"kind": "second-hash", "attribute": "cargoDeps"})
    );

    model.find_versions();
    model.fetch_version("v1.1".to_owned());
    assert_eq!(model.job(), "");
}

#[test]
fn a_patch_tells_whose_pull_request_it_is() {
    let mut model = from_github();

    for (repo, foreign) in [("own/tool", false), ("other/tool", true)] {
        fetched(&mut model, Ok(from_pull(repo, 7)));
        let pull = &model.patch()["pull"];
        assert_eq!(pull["foreign"], foreign, "{repo}");
        assert_eq!(pull["state"], "open");
    }
}

#[test]
fn a_pull_request_of_nixpkgs_is_no_patch() {
    let mut model = from_github();
    fetched(&mut model, Err(PatchError::Recipe(42)));

    assert_eq!(model.recipe(), 42_i32);
    assert_eq!(model.patch(), Value::Null);

    model.dismiss();
    assert_eq!(model.recipe(), 0_i32);
}

#[test]
fn the_time_of_another_package_is_dropped() {
    let mut model = from_github();
    model.handle(CustomiseMsg::Took("other".into(), Duration::from_secs(5)));
    assert_eq!(model.info()["upstream"]["took"], Value::Null);

    model.handle(CustomiseMsg::Took("tool".into(), Duration::from_secs(5)));
    assert_eq!(model.info()["upstream"]["took"], 5_i32);
}

#[test]
fn the_version_of_nixpkgs_replaces_only_the_version() {
    let mut model = from_github();
    catch_up(&mut model);

    assert_eq!(
        model.caught_up(),
        json!({"python3Packages.tool": {"own": "1.1", "nixpkgs": "1.2"}})
    );

    model.hub.mail().changes.take();
    model.use_nixpkgs_version("python3Packages.tool".to_owned());

    let sent = model.hub.mail().changes.take();
    let [ChangesMsg::Customised(attr, custom)] = sent.as_slice() else {
        panic!("one package is staged: {sent:?}");
    };

    assert_eq!(attr.as_str(), "python3Packages.tool");
    assert_eq!(
        custom,
        &Customisation {
            skip_tests: true,
            ..Customisation::default()
        }
    );
}
