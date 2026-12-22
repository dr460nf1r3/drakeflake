use super::Skipped;

#[test]
fn a_tilde_marks_an_entry_kept_without_its_value() {
    for (entry, expected) in [
        ("~a.b", Skipped::Reduced("a.b".to_owned())),
        ("a.b", Skipped::Dropped("a.b".to_owned())),
        ("a.~b", Skipped::Dropped("a.~b".to_owned())),
    ] {
        let skipped = Skipped::from(entry);

        assert_eq!(skipped, expected, "{entry}");
        assert_eq!(skipped.name(), entry.trim_start_matches('~'), "{entry}");
    }
}
