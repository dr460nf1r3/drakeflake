use super::*;

#[test]
fn a_name_starts_with_a_letter_and_stays_one_path_component() {
    for name in ["gaming", "on-battery", "Mesa_26", "x"] {
        assert_eq!(name.parse::<SpecialisationName>().unwrap().as_str(), name);
    }

    for name in [
        "",
        "4k",
        "-x",
        "_x",
        "a b",
        "a/b",
        "..",
        "a.b",
        "a\"b",
        "stra\u{df}e",
    ] {
        assert_eq!(
            name.parse::<SpecialisationName>(),
            Err(InvalidSpecialisation(name.to_owned())),
            "{name:?}"
        );
    }
}
