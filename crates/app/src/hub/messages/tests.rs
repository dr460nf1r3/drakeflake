use super::*;

#[test]
fn warnings_serialise_as_before() {
    for id in [
        WarningId::Output,
        WarningId::Remote,
        WarningId::Missing,
        WarningId::Outside,
        WarningId::NotImported,
        WarningId::Untracked,
    ] {
        let warning = Warning {
            id,
            text: "text".to_owned(),
        };

        assert_eq!(
            serde_json::to_value(&warning).unwrap(),
            serde_json::json!({ "id": id.as_str(), "text": "text" })
        );
    }
}

#[test]
fn modes() {
    assert_eq!("switch".parse(), Ok(Mode::Switch));
    assert_eq!("nope".parse::<Mode>(), Err(UnknownMode));
    assert_eq!(UnknownMode.to_string(), "not a rebuild mode");
    assert!(!Mode::Build.needs_root());
}
