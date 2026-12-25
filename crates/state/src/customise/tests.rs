use super::*;
use crate::ManagedState;

#[test]
fn a_customisation_keeps_its_shape_in_the_state_line() {
    let line = r#"{"options":{},"packages":[],"customised":{"ffmpeg":{"scope":"overlay","arguments":{"withX":{"switch":true},"openssl":{"package":"libressl"},"pulse":"nothing"},"patches":[{"name":"fix.patch","text":"--- a\n"}],"extras":{"mesonFlags":["-Da=b"]},"skip_tests":true}}}"#;
    let state: ManagedState = serde_json::from_str(line).unwrap();
    let custom = &state.customised["ffmpeg"];

    assert_eq!(custom.scope, CustomScope::Overlay);
    assert_eq!(
        custom.arguments[&"pulse".parse().unwrap()],
        Argument::Nothing
    );
    assert_eq!(state.package_count(), 1);

    let again: ManagedState =
        serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();

    assert_eq!(again, state);
}

#[test]
fn a_name_cannot_leave_its_place() {
    for name in ["", "a b", "x = 1; y", "${x}", "with"] {
        name.parse::<ArgumentName>().unwrap_err();
    }

    for name in ["", "../x", "a/b", ".hidden", "-x", "a\"b"] {
        name.parse::<PatchName>().unwrap_err();
    }

    serde_json::from_str::<Customisation>(r#"{"arguments":{"a b":{"switch":true}}}"#).unwrap_err();
    assert_eq!(
        "0001-fix.patch".parse::<PatchName>().unwrap().as_str(),
        "0001-fix.patch"
    );
}
