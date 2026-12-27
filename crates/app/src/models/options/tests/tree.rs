use core::time::Duration;
use std::sync::Arc;
use std::time::Instant;

use drakeflake_render::OptionName;
use drakeflake_store::OptionIndex;
use serde_json::json;

use super::values::{info, model};
use crate::hub::{LoadGeneration, OptionsMsg, TreeNumber};
use crate::models::options::{OptionModel, View};

fn tree() -> OptionModel {
    let infos = vec![
        info("boot.enable", Some("false")),
        info("services.<name>.port", None),
        info("services.ssh.enable", Some("false")),
        info("services.ssh.port", Some("22")),
    ];

    let snapshot = r#"{ "services.ssh.port": { "v": 2222, "u": ["/etc/nixos/a.nix"] } }"#;
    let mut model = model(View::Tree, infos, snapshot);
    model.refresh();
    model.open_tree();
    finish_build(&mut model);
    model.expand_all();
    model
}

fn finish_build(model: &mut OptionModel) {
    let deadline = Instant::now() + Duration::from_secs(10);

    while model.tree_building() {
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(!left.is_zero(), "the tree build never arrived");

        for message in model.view.mailbox(model.hub.mail()).wait_take(left) {
            model.handle(message);
        }
    }
}

fn wait_for_builds(model: &OptionModel, count: usize) -> Vec<(TreeNumber, OptionsMsg)> {
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut builds = Vec::new();

    while builds.len() < count {
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(!left.is_zero(), "only {} builds arrived", builds.len());

        for message in model.view.mailbox(model.hub.mail()).wait_take(left) {
            if let OptionsMsg::TreeBuilt { number, tree: _ } = &message {
                builds.push((*number, message));
            }
        }
    }

    builds.sort_by_key(|(number, _)| core::cmp::Reverse(*number));
    builds
}

fn labels(model: &OptionModel) -> Vec<&str> {
    model.rows.iter().map(|row| row.label.as_str()).collect()
}

#[test]
fn the_tree_waits_for_its_page() {
    let mut model = model(View::Tree, vec![info("boot.enable", None)], "{}");
    model.refresh();

    assert!(model.rows.is_empty() && !model.tree_building());
    assert!(model.view.mailbox(model.hub.mail()).take().is_empty());

    model.open_tree();
    assert!(model.tree_building());
    finish_build(&mut model);
    assert_eq!(labels(&model), ["boot"]);
    model.expand_all();
    assert_eq!(labels(&model), ["boot", "enable"]);
}

#[test]
fn an_older_build_arriving_last_is_dropped() {
    let mut model = tree();
    let index = |names: &[&str]| {
        OptionsMsg::Index(Arc::new(OptionIndex::from_entries(
            names.iter().map(|name| info(name, None)).collect(),
        )))
    };

    model.handle(index(&["old.option"]));
    model.refresh();
    model.handle(index(&["new.a", "new.b"]));
    model.refresh();

    for (_, message) in wait_for_builds(&model, 2) {
        model.handle(message);
    }

    assert!(!model.tree_building());
    assert_eq!(labels(&model), ["new", "a", "b"]);
}

#[test]
fn values_evaluated_during_a_build_are_kept() {
    let mut model = model(View::Tree, vec![info("boot.enable", Some("false"))], "{}");
    model.refresh();
    model.open_tree();

    model.handle(OptionsMsg::Value {
        name: "boot.enable".into(),
        result: Ok(json!(true)),
        generation: LoadGeneration::default(),
    });
    model.refresh_values();
    finish_build(&mut model);
    model.expand_all();

    assert_eq!(
        shown(&model).get(1),
        Some(&("boot.enable".to_owned(), "true".to_owned()))
    );
}

fn shown(model: &OptionModel) -> Vec<(String, String)> {
    model
        .rows
        .iter()
        .map(|row| (row.name.clone(), row.value.clone()))
        .collect()
}

#[test]
fn the_tree_lists_folders_and_values_without_templates() {
    let model = tree();
    let node = |name: &str| model.rows.iter().find(|row| row.name == name).unwrap();

    assert_eq!(
        model
            .rows
            .iter()
            .map(|row| row.label.as_str())
            .collect::<Vec<_>>(),
        ["boot", "enable", "services", "ssh", "enable", "port"]
    );
    assert_eq!(node("services.ssh.port").value, "2222");
    assert_eq!(node("services.ssh.port").set_by, "user");
    assert_eq!(node("services.ssh.enable").value, "false");
    assert_eq!(
        (
            node("services.ssh").depth,
            node("services.ssh").option_count
        ),
        (1_i32, 2_i32)
    );
    assert!(!node("services.ssh").is_option);
    assert!(model.rows.iter().all(|row| row.open));
    assert_eq!(
        model.top_folders().collect::<Vec<_>>(),
        ["boot", "services"]
    );
}

#[test]
fn values_arriving_later_update_nodes_in_place() {
    let mut model = tree();
    model.tree.collapsed.insert("boot".to_owned());
    model.show_tree();

    model.handle(OptionsMsg::Value {
        name: "boot.enable".into(),
        result: Ok(json!(true)),
        generation: LoadGeneration::default(),
    });
    model.handle(OptionsMsg::Value {
        name: "services.ssh.enable".into(),
        result: Ok(json!(true)),
        generation: LoadGeneration::default(),
    });
    model.handle(OptionsMsg::Value {
        name: "not.in.tree".into(),
        result: Ok(json!(1_i32)),
        generation: LoadGeneration::default(),
    });
    model.refresh_values();

    assert_eq!(
        shown(&model),
        [
            ("boot".to_owned(), String::new()),
            ("services".to_owned(), String::new()),
            ("services.ssh".to_owned(), String::new()),
            ("services.ssh.enable".to_owned(), "true".to_owned()),
            ("services.ssh.port".to_owned(), "2222".to_owned()),
        ]
    );
    assert!(!model.rows.first().unwrap().open);
    assert_eq!(
        model
            .tree
            .shown_rows
            .get(&OptionName::from("services.ssh.port")),
        Some(&4)
    );
    assert_eq!(
        model.tree.shown_rows.get(&OptionName::from("boot.enable")),
        None
    );
    assert_eq!(model.tree.changed_values, Vec::<String>::new());

    model.tree.collapsed.clear();
    model.show_tree();
    assert_eq!(
        shown(&model).get(1),
        Some(&("boot.enable".to_owned(), "true".to_owned()))
    );
}

#[test]
fn a_filtered_tree_opens_and_the_whole_one_folds_again() {
    let mut model = tree();

    model.set_only_user(true);
    finish_build(&mut model);
    assert_eq!(labels(&model), ["services", "ssh", "port"]);

    model.collapse_all();
    model.set_namespace("services".to_owned());
    finish_build(&mut model);
    assert_eq!(labels(&model), ["services"]);

    model.set_only_user(false);
    model.set_namespace(String::new());
    finish_build(&mut model);
    assert_eq!(labels(&model), ["boot", "services"]);

    model.set_show_templated(true);
    model.expand_all();
    finish_build(&mut model);
    assert!(labels(&model).contains(&"<name>"));
}
