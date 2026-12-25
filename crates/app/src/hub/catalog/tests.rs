use core::time::Duration;

use drakeflake_exec::ExecError;
use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};
use drakeflake_store::PackageIndex;

use super::*;
use crate::hub::test_support::{console_lines, fresh, local_target};

const WAIT: Duration = Duration::from_secs(10);
const INDEX: &str = r#"{"kate": {"v": "1", "d": ""}, "hello": {"v": "2", "d": ""}}"#;
const STORED: &str = r#"{"languages": [], "built": "", "apps": [
  {"id": "1", "attr": "hello", "name": "Hello", "summary": "", "description": [], "categories": [], "icon": null, "homepage": null},
  {"id": "2", "attr": "gone", "name": "Gone", "summary": "", "description": [], "categories": [], "icon": null, "homepage": null},
  {"id": "3", "attr": "kdePackages.kate", "name": "Kate", "summary": "", "description": [], "categories": [], "icon": null, "homepage": null},
  {"id": "4", "attr": "mate.gone", "name": "Gone Too", "summary": "", "description": [], "categories": [], "icon": null, "homepage": null}
]}"#;

/// A hub with a stored list, a package index and `eval` as the answer of `nix eval`.
fn hub(
    eval: impl Fn() -> Result<drakeflake_exec::Captured, ExecError> + Send + Sync + 'static,
) -> (tempfile::TempDir, Arc<Hub>) {
    let dir = tempfile::tempdir().unwrap();

    let (_runner, context) = ScriptedRunner::start(move |call: &Call| {
        if call.has_arg("eval") {
            eval()
        } else if call.has_arg("metadata") {
            Ok(success(r#"{"locked": {"narHash": "sha256-abc"}}"#))
        } else {
            Ok(success(""))
        }
    });

    let hub = Arc::new(Hub::with_context(context));
    let target = local_target(dir.path());
    let cache = hub.caches().for_target(&target);
    assert!(cache.store_packages::<PackageIndex>(&fresh(INDEX)).saved);
    hub.session().update(|state| state.target = Some(target));

    let folder = hub.caches().path().unwrap().join(FOLDER);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("apps.json"), STORED).unwrap();

    (dir, hub)
}

fn loaded(hub: &Arc<Hub>) -> Loaded {
    load(hub, Languages::default());

    match hub.mail.catalog.wait_take(WAIT).pop() {
        Some(CatalogMsg::Loaded(loaded)) => loaded.unwrap(),
        other => panic!("unexpected {other:?}"),
    }
}

fn names(loaded: Loaded) -> Vec<String> {
    match loaded {
        Loaded::Shown { catalog, icons: _ } => {
            catalog.apps.into_iter().map(|app| app.name).collect()
        }
        other @ (Loaded::Absent | Loaded::NoPackages) => panic!("unexpected {other:?}"),
    }
}

#[test]
fn only_apps_with_a_package_are_listed() {
    let (_dir, hub) = hub(|| Ok(success(r#"["kdePackages.kate"]"#)));

    assert_eq!(names(loaded(&hub)), ["Hello", "Kate"]);
}

#[test]
fn apps_of_the_index_are_listed_when_nix_cannot_look_into_sets() {
    let (_dir, hub) = hub(|| Ok(failure("error: boom")));

    assert_eq!(names(loaded(&hub)), ["Hello"]);
    assert!(
        console_lines(&hub)
            .iter()
            .any(|line| line.contains("Apps of package sets are not listed"))
    );
}

#[test]
fn without_a_list_or_an_index_nothing_is_shown() {
    let (_dir, hub) = hub(|| Ok(success("[]")));
    hub.session().update(|state| state.target = None);
    assert!(matches!(loaded(&hub), Loaded::NoPackages));

    std::fs::remove_dir_all(hub.caches().path().unwrap().join(FOLDER)).unwrap();
    assert!(matches!(loaded(&hub), Loaded::Absent));
}
