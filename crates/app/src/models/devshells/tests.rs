mod recorded;

use drakeflake_config::Config;
use drakeflake_flake::{ShellFacts, ShellPackage};

use super::*;
use crate::hub::changeset::{Affects, ChangeSet, FileChange};
use crate::hub::devshells::Shell;
use crate::hub::test_support::{local_target, set_target};
use crate::models::config::SaveTo;
use crate::startup::Overrides;

struct Fixture {
    dir: tempfile::TempDir,
    model: DevShellsModel,
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let hub = Arc::<Hub>::default();
        let config = SavedConfig::new(
            Arc::clone(&hub),
            Config::default(),
            Overrides::default(),
            SaveTo::File(dir.path().join("config.toml")),
        );

        Self {
            dir,
            model: DevShellsModel::new(hub, Rc::new(config)),
        }
    }

    fn folder(&self, name: &str) -> String {
        let folder = self.dir.path().canonicalize().unwrap().join(name);
        std::fs::create_dir_all(&folder).unwrap();
        folder.to_str().unwrap().to_owned()
    }
}

fn shell(name: &str) -> Shell {
    Shell {
        name: name.to_owned(),
        facts: Ok(ShellFacts {
            packages: vec![ShellPackage {
                name: "hello".to_owned(),
                version: "2.12".to_owned(),
            }],
            hook: true,
        }),
        listed: Ok(vec!["hello".into()]),
    }
}

fn plan(allow: bool) -> ShellPlan {
    let change = FileChange {
        file: "flake.nix".to_owned(),
        before: String::new(),
        after: "{ }".to_owned(),
        diff: "@@".to_owned(),
    };

    ShellPlan {
        dir: "/project".into(),
        changes: ChangeSet::new(vec![change], Affects::Anything),
        shell: Some("default".to_owned()),
        repository: true,
        allow,
    }
}

#[test]
fn a_folder_is_remembered_and_forgotten() {
    let mut fixture = Fixture::new();
    let folder = fixture.folder("a");

    assert_eq!(fixture.model.add(folder.clone()), "");
    let view = fixture.model.view();
    assert_eq!(view["folders"], json!([{"path": folder, "loaded": false}]));
    assert_eq!(view["folder"], json!(folder));
    assert_eq!(view["contents"], "empty");

    fixture.model.forget(folder);
    assert_eq!(fixture.model.view()["folders"], json!([]));
    assert_eq!(fixture.model.view()["folder"], "");

    assert!(
        fixture
            .model
            .add("/does/not/exist".to_owned())
            .contains("/does/not/exist")
    );
}

#[test]
fn a_flake_without_git_is_only_read_when_asked() {
    let mut fixture = Fixture::new();
    let folder = fixture.folder("a");
    std::fs::write(format!("{folder}/flake.nix"), "{ }").unwrap();

    fixture.model.add(folder.clone());
    assert_eq!(fixture.model.view()["contents"], "flake");
    assert_eq!(fixture.model.view()["reading"], false);

    std::fs::create_dir_all(format!("{folder}/.git")).unwrap();
    fixture.model.choose(folder);
    assert_eq!(fixture.model.view()["reading"], true);
}

#[test]
fn the_loaded_flake_is_the_first_folder_and_goes_with_it() {
    let mut fixture = Fixture::new();
    let loaded = fixture.folder("system");
    let other = fixture.folder("other");
    fixture.model.add(other.clone());
    fixture.model.forget(other.clone());
    fixture.model.add(other.clone());

    set_target(&fixture.model.hub, Some(local_target(loaded.as_ref())));
    fixture.model.select(None);
    fixture.model.load();

    let view = fixture.model.view();
    assert_eq!(view["folder"], json!(loaded));
    assert_eq!(
        view["folders"],
        json!([{"path": loaded, "loaded": true}, {"path": other, "loaded": false}])
    );

    set_target(&fixture.model.hub, None);
    fixture.model.handle(DevShellsMsg::Reset);
    assert_eq!(fixture.model.view()["folder"], "");

    fixture.model.choose(other.clone());
    fixture.model.handle(DevShellsMsg::Reset);
    assert_eq!(fixture.model.view()["folder"], json!(other));
}

#[test]
fn a_broken_shell_offers_an_undo_and_a_ready_one_does_not() {
    let mut fixture = Fixture::new();
    fixture.model.written = Some(plan(false));

    fixture
        .model
        .handle(DevShellsMsg::Written(Outcome::Succeeded));
    assert_eq!(fixture.model.view()["outcome"]["state"], "checking");

    fixture.model.dismiss();
    assert_eq!(fixture.model.view()["outcome"]["state"], "checking");

    fixture
        .model
        .handle(DevShellsMsg::Checked(Err("no helo".to_owned())));
    let outcome = fixture.model.view()["outcome"].clone();
    assert_eq!(
        (&outcome["state"], &outcome["detail"]),
        (&json!("broken"), &json!("no helo"))
    );

    fixture.model.written = Some(plan(false).reversed());
    fixture
        .model
        .handle(DevShellsMsg::Written(Outcome::Succeeded));
    assert_eq!(fixture.model.view()["outcome"]["state"], "undone");
    assert!(fixture.model.written.is_none());
}

#[test]
fn a_new_shell_gets_a_free_name() {
    let mut fixture = Fixture::new();
    let lines = |model: &DevShellsModel, template: &str| {
        model.lines(template.to_owned(), vec!["jq".to_owned()])
    };

    assert!(lines(&fixture.model, "go").contains(".default ="));

    fixture.model.shells = Some(Shells {
        shells: vec![shell("default")],
        other_platforms: 0,
    });

    let go = lines(&fixture.model, "go");
    assert!(go.contains(".go =") && go.contains("pkgs.gopls") && go.contains("pkgs.jq"));
    assert!(lines(&fixture.model, "empty").contains(".shell ="));
    assert_eq!(lines(&fixture.model, "cobol"), "");
}

#[test]
fn the_page_names_each_template() {
    let script = include_str!("../../../../../src/qml/pages/devshells/templates.js");
    let names = Template::ALL.map(Template::as_str).into();

    assert_eq!(crate::hub::test_support::script_cases(script), names);
}
