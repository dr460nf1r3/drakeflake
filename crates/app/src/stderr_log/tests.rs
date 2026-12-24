use super::*;

#[test]
fn qt_tags_become_levels() {
    assert_eq!(
        split_tag("\u{1}warning\u{1}qml: Binding loop"),
        (Some(Level::Warn), "qml: Binding loop")
    );
    assert_eq!(split_tag("\u{1}critical\u{1}x"), (Some(Level::Error), "x"));
    assert_eq!(split_tag("plain text"), (None, "plain text"));
}

#[test]
fn lines_lose_their_ending_and_untagged_ones_are_info() {
    let cases = [
        ("\u{1}warning\u{1}qml: x\r\n", Level::Warn, "qml: x"),
        ("\u{1}debug\u{1}y\n", Level::Debug, "y"),
        ("child output\n", Level::Info, "child output"),
        ("\u{1}warning half\n", Level::Info, "\u{1}warning half"),
        ("\n", Level::Info, ""),
    ];

    for (line, level, text) in cases {
        assert_eq!(line_level(line), (level, text), "{line:?}");
    }
}

#[test]
fn only_exact_known_noise_is_hidden() {
    assert!(is_known_noise("qmlRegisterType requires absolute URLs."));
    assert!(is_known_noise(
        "Unknown type of change in KGlobalSettings::slotNotifyChange:  7"
    ));
    assert!(!is_known_noise("qml: Binding loop detected"));
}

#[test]
fn endless_lines_are_read_in_pieces() {
    let mut text = vec![b'a'; MAX_LINE * 2 + 3];
    text.extend_from_slice(b"\nnext\n");
    let mut input = std::io::Cursor::new(text);
    let mut bytes = Vec::new();
    let mut lengths = Vec::new();

    while read_line(&mut input, &mut bytes).unwrap() > 0 {
        lengths.push(bytes.len());
        bytes.clear();
    }

    assert_eq!(lengths, [MAX_LINE, MAX_LINE, 4, 5]);
}

#[test]
fn pattern_matches_the_parser() {
    let rendered = qt_message_pattern()
        .replace("%{type}", "info")
        .replace("%{if-category}%{category}: %{endif}", "")
        .replace("%{message}", "hello");

    assert_eq!(split_tag(&rendered), (Some(Level::Info), "hello"));
}

#[test]
fn started_programs_do_not_inherit_the_reading_end() {
    let (reader, _writer) = private_pipe().unwrap();

    assert!(
        rustix::io::fcntl_getfd(&reader)
            .unwrap()
            .contains(rustix::io::FdFlags::CLOEXEC)
    );
}
