mod recorded;

use std::rc::Rc;
use std::sync::Arc;

use super::SettingsModel;
use crate::hub::SettingsMsg;
use crate::models::config::{SaveTo, SavedConfig};
use crate::startup::Overrides;

#[test]
fn invalid_settings_are_refused_without_saving() {
    let mut model = SettingsModel::default();
    let layout = (model.layout_mode(), model.layout_rules());
    let level = model.log_level();

    assert_eq!(
        model.set_layout("weird".to_owned(), String::new()),
        "Unknown layout \"weird\""
    );
    let rules = model.set_layout(
        "area".to_owned(),
        "services = x.nix\nno rule here".to_owned(),
    );

    assert!(rules.starts_with("line 2: "), "{rules}");
    assert_eq!((model.layout_mode(), model.layout_rules()), layout);

    assert_eq!(
        model.set_tray_interval("check_hours".to_owned(), -1),
        "-1 is not allowed for check_hours"
    );
    assert_eq!(
        model.set_tray_interval("health_minutes".to_owned(), 0),
        "0 is not allowed for health_minutes"
    );
    assert_eq!(
        model.set_tray_interval("weekly".to_owned(), 3),
        "weekly is not a tray interval"
    );
    model.set_log_level("loud".to_owned());
    assert_eq!(model.log_level(), level);

    assert_eq!(model.relay.system.take().len(), 0);
}

#[test]
fn valid_settings_are_saved_without_the_overrides() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("config.toml");
    let saved = drakeflake_config::Config::default();
    let overrides = Overrides {
        flake: Some("/from/env".to_owned()),
        ..Overrides::default()
    };

    let config = SavedConfig::new(Arc::default(), saved, overrides, SaveTo::File(path.clone()));
    let mut model = SettingsModel {
        config: Rc::new(config),
        ..SettingsModel::default()
    };

    assert_eq!(
        model.set_layout("area".to_owned(), "services = x.nix".to_owned()),
        ""
    );

    let written = drakeflake_config::load_from(&path).expect("saved config");
    assert_eq!(written.layout.mode.to_string(), "area");
    assert_eq!(written.layout.rules.len(), 1);
    assert_eq!(
        written.targets.active().nix.flake_path,
        drakeflake_config::default_flake_path()
    );
    assert_eq!(model.relay.system.take().len(), 1);
}

#[test]
fn the_global_menu_probe_answers_later() {
    let mut model = SettingsModel::default();
    assert!(!model.global_menu());

    model
        .hub
        .mail()
        .settings
        .post(SettingsMsg::GlobalMenu(true));
    model.drain();

    assert!(model.global_menu());
}

#[test]
fn the_explanations_are_shown_until_they_are_turned_off() {
    let mut model = SettingsModel::default();
    assert!(model.show_terms());

    model.set_show_terms(false);
    assert!(!model.show_terms());
}
