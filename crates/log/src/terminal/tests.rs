use super::*;

#[test]
fn only_a_terminal_gets_colour() {
    assert!(!wants_color(false));
}

#[test]
fn echo_works_without_a_terminal_set() {
    echo(SystemTime::now(), log::Level::Info, "test", "line");
}

#[test]
fn only_the_colour_style_adds_escape_codes() {
    for (style, escaped) in [(Style::Plain, false), (Style::Color, true)] {
        let line = format_record(
            SystemTime::UNIX_EPOCH,
            log::Level::Warn,
            "hub",
            "slow",
            style,
        );

        assert_eq!(line.contains('\x1b'), escaped, "{style:?}: {line:?}");
        assert!(line.ends_with("slow\n"), "{style:?}: {line:?}");
    }
}
