use std::path::Path;

use drakeflake_file::Rendered;
use serde_json::{Value, json};

use super::sources::{from_pull, pin};
use super::{Check, check, model_with_managed, setting};
use crate::hub::ChangesMsg;
use crate::hub::pins::Pinned;
use crate::models::changes::{ChangeModel, impact, preview};
use crate::models::recorded;

const HARDWARE: &str = "lenovo/thinkpad/t480";

fn failed_checks() -> impl Iterator<Item = (&'static str, Value)> {
    recorded::explained().into_iter().map(|explained| {
        let mut model = ChangeModel::default();
        let failed = Check {
            explained: Some(Box::new(explained)),
            ..check("true")
        };

        model.checks.insert(setting("a.enable"), failed);
        ("failed_check", model.failed_check())
    })
}

fn model() -> ChangeModel {
    let mut model = model_with_managed();
    let inner = model.managed.clone();

    model
        .managed
        .specialisations
        .insert("gaming".parse().unwrap(), inner);
    model.managed.modules.insert(HARDWARE.parse().unwrap());
    model
        .managed
        .sources
        .insert(drakeflake_state::Origin::Hardware, pin('1'));

    model.stage_setting(
        "users.users.web-1.shell".into(),
        "string".into(),
        "bash".into(),
        json!({ "priority": "force", "mode": "typed", "host": "alpha" }),
    );
    model.stage_package_in("vim".into(), true, "home:alice".into());
    model.handle(ChangesMsg::Pinned(Pinned::Package(
        "git".into(),
        from_pull("fixes a crash"),
        pin('2'),
    )));
    model.refresh();
    model
}

#[test]
fn the_model_is_recorded() {
    let model = model();
    let none = String::new;
    let shell = "users.users.web-1.shell";
    let mut examples = vec![
        ("staged_settings", model.staged_settings(shell.to_owned())),
        ("staged_settings", model.staged_settings("none".to_owned())),
        (
            "priority_choices",
            model.priority_choices(
                "list of string".to_owned(),
                none(),
                "typed".to_owned(),
                none(),
            ),
        ),
        (
            "field_start",
            model.field_start(
                "b.names".to_owned(),
                none(),
                json!({ "type": "list of string", "current": "x", "defined": true }),
            ),
        ),
        (
            "preview_files",
            preview::files_value(
                Path::new("/flake/drakeflake.nix"),
                &Rendered {
                    entry: "{ }".to_owned(),
                    parts: Vec::new(),
                },
            ),
        ),
        ("setting", model.setting("a.enable".to_owned(), none())),
        ("setting", model.setting("b.enable".to_owned(), none())),
        ("package_states", model.package_states("git".to_owned())),
        ("failed_check", model.failed_check()),
        ("specialisations", model.specialisations()),
        ("managed_list", model.managed_list()),
        ("source_list", model.source_list()),
        ("entries", model.entries("users.users".to_owned())),
        (
            "entry_options",
            model.entry_options("users.users.web-1".to_owned(), none()),
        ),
    ];

    examples.extend(impact::tests::every_form().map(|form| ("impact", form)));
    examples.extend(failed_checks());
    recorded::check("changes", &examples);
}
