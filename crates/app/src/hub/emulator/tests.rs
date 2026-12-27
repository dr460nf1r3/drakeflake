use super::*;

fn emulator() -> Emulator {
    Emulator::new(40, 10)
}

fn plain(text: &str) -> Row {
    Row::from(vec![span(Style::default(), text)])
}

fn span(style: Style, text: &str) -> Span {
    Span {
        style,
        text: text.to_owned(),
    }
}

fn styled(emulator: &mut Emulator) -> Vec<Row> {
    emulator
        .take_changes()
        .map(|changes| changes.rows)
        .unwrap_or_default()
}

fn shown(emulator: &mut Emulator) -> Vec<String> {
    styled(emulator).iter().map(Row::text).collect()
}

#[test]
fn a_fresh_terminal_has_no_changes() {
    assert_eq!(emulator().take_changes(), None);
}

#[test]
fn plain_lines_are_reported_once() {
    let mut terminal = emulator();
    terminal.feed(b"first\r\nlast");

    assert_eq!(
        terminal.take_changes(),
        Some(Changes {
            scrolled: Vec::new(),
            first: 0,
            rows: vec![plain("first"), plain("last")],
            total: 2,
        })
    );
    assert_eq!(terminal.take_changes(), None);
}

#[test]
fn trailing_blanks_are_not_rows() {
    let mut terminal = emulator();
    terminal.feed(b"padded   \r\n");

    assert_eq!(shown(&mut terminal), ["padded".to_owned()]);
}

#[test]
fn colours_and_bold_come_back_as_spans() {
    let mut terminal = emulator();
    terminal.feed(b"\x1b[1;32mok\x1b[m and \x1b[38;5;9mbright");

    let green = Style {
        fg: Colour::Ansi(2),
        attrs: Attrs::BOLD,
        ..Style::default()
    };

    let indexed = Style {
        fg: Colour::Indexed(9),
        ..Style::default()
    };

    assert_eq!(
        styled(&mut terminal),
        [Row::from(vec![
            span(green, "ok"),
            span(Style::default(), " and "),
            span(indexed, "bright"),
        ])]
    );
}

#[test]
fn true_colours_come_back_whole() {
    let mut terminal = emulator();
    terminal.feed(b"\x1b[48;2;1;2;3mback");

    let back = Style {
        bg: Colour::Rgb(1, 2, 3),
        ..Style::default()
    };

    assert_eq!(styled(&mut terminal), [Row::from(vec![span(back, "back")])]);
}

#[test]
fn inverse_is_part_of_the_style() {
    let mut terminal = emulator();
    terminal.feed(b"\x1b[7;31mX");

    let inverse = Style {
        fg: Colour::Ansi(1),
        attrs: Attrs::INVERSE,
        ..Style::default()
    };

    assert_eq!(styled(&mut terminal), [Row::from(vec![span(inverse, "X")])]);
}

#[test]
fn styled_blanks_at_the_end_are_dropped() {
    let mut terminal = emulator();
    terminal.feed(b"text\x1b[41m   \x1b[m");

    assert_eq!(styled(&mut terminal), [plain("text")]);
}

#[test]
fn other_escapes_leave_only_text() {
    let mut terminal = emulator();
    terminal.feed(b"\x1b]8;;https://x\x1b\\link\x1b]8;;\x1b\\ \x1b]0;title\x07\x1b7saved\x1b8");

    assert_eq!(shown(&mut terminal), ["link saved".to_owned()]);
}

#[test]
fn a_cursor_move_rewrites_the_row() {
    let mut terminal = emulator();
    terminal.feed(b"old\r\n");
    shown(&mut terminal);

    terminal.feed(b"\x1b[1Anew\r\n");

    assert_eq!(shown(&mut terminal), ["new".to_owned()]);
}

#[test]
fn an_erased_row_is_empty() {
    let mut terminal = emulator();
    terminal.feed(b"abcdef\r\x1b[Kxy");

    assert_eq!(shown(&mut terminal), ["xy".to_owned()]);
}

#[test]
fn a_charset_selection_is_not_text() {
    let mut terminal = emulator();
    terminal.feed(b"\x1b(B\x1b[mplain");

    assert_eq!(shown(&mut terminal), ["plain".to_owned()]);
}

#[test]
fn a_synchronized_update_lands_whole() {
    let mut terminal = emulator();
    terminal.feed(b"\x1b[?2026h\x1b[2Ktree\r\nleaves\x1b[?2026l");

    assert_eq!(
        shown(&mut terminal),
        ["tree".to_owned(), "leaves".to_owned()]
    );
}

#[test]
fn wide_characters_take_one_cell() {
    let mut terminal = emulator();
    terminal.feed("あ\r\n".as_bytes());

    assert_eq!(shown(&mut terminal), ["あ".to_owned()]);
}

#[test]
fn only_touched_rows_are_reported() {
    let mut terminal = emulator();
    terminal.feed(b"a\r\nb\r\nc\r\n");
    shown(&mut terminal);

    terminal.feed(b"\x1b[2;5Hx");

    assert_eq!(
        terminal.take_changes(),
        Some(Changes {
            scrolled: Vec::new(),
            first: 1,
            rows: vec![plain("b   x"), plain("c")],
            total: 3,
        })
    );
}

#[test]
fn the_cursor_line_is_the_unfinished_one() {
    let mut terminal = emulator();
    terminal.feed(b"Apply? [y/N] ");

    assert_eq!(terminal.unfinished_line(), Some("Apply? [y/N]".to_owned()));

    terminal.feed(b"\r\nbuilt\r\n");

    assert_eq!(terminal.unfinished_line(), None);
}

#[test]
fn resizing_keeps_the_grid_usable() {
    let mut terminal = emulator();
    terminal.feed(b"kept\r\n");
    terminal.resize(20, 5);

    let changes = terminal.take_changes().unwrap();
    assert_eq!(changes.total, 1);
    assert!(changes.rows.iter().any(|row| row.text().contains("kept")));
}

#[test]
fn text_attributes_come_back_as_flags() {
    for (sgr, attrs) in [
        ("2", Attrs::FAINT),
        ("3", Attrs::ITALIC),
        ("4", Attrs::UNDERLINE),
        ("8", Attrs::HIDDEN),
        ("9", Attrs::STRIKEOUT),
    ] {
        let mut terminal = emulator();
        terminal.feed(format!("\x1b[{sgr}mx").as_bytes());

        let style = Style {
            attrs,
            ..Style::default()
        };

        assert_eq!(
            styled(&mut terminal),
            [Row::from(vec![span(style, "x")])],
            "SGR {sgr}"
        );
    }
}

#[test]
fn bright_colours_are_the_upper_eight() {
    let mut terminal = emulator();
    terminal.feed(b"\x1b[91mx");

    let bright = Style {
        fg: Colour::Ansi(9),
        ..Style::default()
    };

    assert_eq!(styled(&mut terminal), [Row::from(vec![span(bright, "x")])]);
}

#[test]
fn dim_named_colours_are_faint() {
    use alacritty_terminal::term::cell::Cell;
    use alacritty_terminal::vte::ansi::{Color, NamedColor};

    let cell = Cell {
        fg: Color::Named(NamedColor::DimRed),
        ..Cell::default()
    };

    assert_eq!(
        Style::from(&cell),
        Style {
            fg: Colour::Ansi(1),
            attrs: Attrs::FAINT,
            ..Style::default()
        }
    );
}

#[test]
fn an_erased_last_row_reports_no_rows_past_the_end() {
    let mut terminal = emulator();
    terminal.feed(b"a\r\nb\r\nc");
    shown(&mut terminal);

    terminal.feed(b"\x1b[2K");

    assert_eq!(
        terminal.take_changes(),
        Some(Changes {
            scrolled: Vec::new(),
            first: 2,
            rows: Vec::new(),
            total: 2,
        })
    );
}

#[test]
fn rows_that_leave_the_screen_are_handed_over_once() {
    let mut terminal = Emulator::new(40, 2);
    terminal.feed(b"a\r\nb\r\nc\r\nd");

    assert_eq!(
        terminal.take_changes(),
        Some(Changes {
            scrolled: vec![plain("a"), plain("b")],
            first: 0,
            rows: vec![plain("c"), plain("d")],
            total: 2,
        })
    );

    terminal.feed(b"\r\ne");
    let changes = terminal.take_changes().unwrap();
    assert_eq!(changes.scrolled, [plain("c")]);
    assert_eq!(changes.rows, [plain("d"), plain("e")]);
}

#[test]
fn all_rows_of_a_run_nobody_watched_are_there_at_the_end() {
    let mut terminal = Emulator::new(40, 2);
    terminal.feed(b"a\r\nb\r\nc");

    let rows: Vec<String> = terminal.rows().map(|row| row.text()).collect();
    assert_eq!(rows, ["a", "b", "c"]);
}

#[test]
fn a_tab_keeps_its_columns() {
    let mut emulator = emulator();
    emulator.feed(b"1234567\tok\r\n\tmodified:\r\n\t");

    assert_eq!(
        shown(&mut emulator),
        [
            "1234567 ok".to_owned(),
            format!("{}modified:", " ".repeat(8))
        ]
    );
}

#[test]
fn combining_marks_stay_with_their_character() {
    let mut emulator = emulator();
    emulator.feed("e\u{301}te\u{301}".as_bytes());

    assert_eq!(shown(&mut emulator), ["e\u{301}te\u{301}"]);
}

#[test]
fn a_line_after_the_dots_of_wget_shows_nothing_of_them() {
    let mut screen = Emulator::new(80, 24);
    screen.feed(b"    50K .......... ..........   2% 1.2M 57s\r\nerror: lost\r\n");

    assert_eq!(
        screen.rows().map(|row| row.text()).collect::<Vec<_>>(),
        ["error: lost"]
    );
}

#[test]
fn the_dots_of_wget_take_one_line() {
    let mut screen = Emulator::new(80, 24);
    screen.feed(b"Saving to: STDOUT\r\n\r\n");

    for (start, percent) in [(0_u32, 0_u32), (50, 1), (100, 2)] {
        let line = format!("{start:>6}K .......... .......... {percent:>3}% 1.2M 57s\r\n");
        let (head, tail) = line.split_at(12);
        screen.feed(head.as_bytes());
        screen.feed(tail.as_bytes());
    }

    screen.feed(b"\r\nwritten to stdout\r\n");

    assert_eq!(
        screen.rows().map(|row| row.text()).collect::<Vec<_>>(),
        [
            "Saving to: STDOUT",
            "",
            "   100K .......... ..........   2% 1.2M 57s",
            "written to stdout",
        ]
    );
}
