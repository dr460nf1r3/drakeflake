use serde_json::json;

use super::model_with_managed;
use super::sources::{from_pull, pin};
use crate::hub::ChangesMsg;
use crate::hub::pins::Pinned;
use crate::models::changes::{ChangeModel, impact};
use crate::models::recorded;

const HARDWARE: &str = "lenovo/thinkpad/t480";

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
        ("setting", model.setting("a.enable".to_owned(), none())),
        ("setting", model.setting("b.enable".to_owned(), none())),
        ("package_states", model.package_states("git".to_owned())),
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
    recorded::check("changes", &examples);
}
