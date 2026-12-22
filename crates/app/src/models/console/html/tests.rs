use super::*;
use crate::hub::emulator::{Span, Style};

fn span(fg: Colour, attrs: Attrs, text: &str) -> Span {
    Span {
        style: Style {
            fg,
            attrs,
            ..Style::default()
        },
        text: text.to_owned(),
    }
}

fn html(spans: Vec<Span>, palette: &[String]) -> String {
    row_to_html(&Row::from(spans), palette)
}

fn theme() -> Vec<String> {
    (0_u8..8_u8).map(|index| format!("#00000{index}")).collect()
}

#[test]
fn styles_become_tags() {
    let none = Attrs::default();

    assert_eq!(
        html(vec![span(Colour::Default, none, "plain <b>")], &[]),
        "plain&nbsp;&lt;b&gt;"
    );
    assert_eq!(
        html(
            vec![
                span(Colour::Ansi(2), Attrs::BOLD, "ok"),
                span(Colour::Default, none, " done"),
            ],
            &[]
        ),
        "<font color=\"#27ae60\"><b>ok</b></font>&nbsp;done"
    );
    assert_eq!(
        html(vec![span(Colour::Ansi(1), none, "red")], &theme()),
        "<font color=\"#000001\">red</font>"
    );
    assert_eq!(
        html(vec![span(Colour::Default, Attrs::BOLD, "b")], &theme()),
        "<b>b</b>"
    );
}

#[test]
fn palette_entries_outside_hex_colours_fall_back() {
    let theme = vec!["\"><img src=\"https://example.org/x\">".to_owned()];

    assert_eq!(
        html(vec![span(Colour::Ansi(1), Attrs::default(), "red")], &theme),
        "<font color=\"#da4453\">red</font>"
    );
}

#[test]
fn colours_map_to_the_theme_or_stay_true() {
    let mut theme = theme();
    theme[2] = String::new();

    for (colour, color) in [
        (Colour::Ansi(12), "#000004"),
        (Colour::Indexed(9), "#000001"),
        (Colour::Ansi(2), "#27ae60"),
        (Colour::Rgb(255, 0, 16), "#ff0010"),
    ] {
        assert_eq!(
            html(vec![span(colour, Attrs::default(), "x")], &theme),
            format!("<font color=\"{color}\">x</font>"),
            "{colour:?}"
        );
    }
}

#[test]
fn control_characters_are_dropped() {
    assert_eq!(
        html(
            vec![span(Colour::Default, Attrs::default(), "a & b\u{7}\t")],
            &[]
        ),
        "a&nbsp;&amp;&nbsp;b"
    );
}

#[test]
fn every_angle_bracket_left_opens_one_of_the_own_tags() {
    const TEXTS: [&str; 6] = ["<", ">", "<script>", "&", "x", "\u{1b}[1m"];
    const TAGS: [&str; 12] = [
        "<span style=\"background-color:#",
        "</span>",
        "<font color=\"#",
        "</font>",
        "<b>",
        "</b>",
        "<i>",
        "</i>",
        "<u>",
        "</u>",
        "<s>",
        "</s>",
    ];
    const ATTRS: [Attrs; 7] = [
        Attrs::BOLD,
        Attrs::FAINT,
        Attrs::ITALIC,
        Attrs::UNDERLINE,
        Attrs::INVERSE,
        Attrs::HIDDEN,
        Attrs::STRIKEOUT,
    ];
    let colours = [Colour::Default, Colour::Ansi(1), Colour::Rgb(1, 2, 3)];
    let theme = vec!["\"><img src=x>".to_owned(), "#123".to_owned()];

    for first in TEXTS {
        for second in TEXTS {
            for (colour, attrs) in colours
                .into_iter()
                .flat_map(|colour| ATTRS.map(|attrs| (colour, attrs)))
            {
                let spans = vec![
                    span(colour, attrs, first),
                    Span {
                        style: Style {
                            fg: Colour::Ansi(0),
                            bg: colour,
                            attrs: Attrs::default(),
                        },
                        text: second.to_owned(),
                    },
                ];

                let html = html(spans, &theme);

                for (at, _) in html.match_indices('<') {
                    let rest = html.get(at..).unwrap_or_default();
                    assert!(
                        TAGS.iter().any(|tag| rest.starts_with(tag)),
                        "{first:?} {second:?} gave {html:?}"
                    );
                }
            }
        }
    }
}

fn styled(style: Style, palette: &[String]) -> String {
    html(
        vec![Span {
            style,
            text: "x y".to_owned(),
        }],
        palette,
    )
}

fn with(attrs: Attrs) -> Style {
    Style {
        attrs,
        ..Style::default()
    }
}

fn console_theme() -> Vec<String> {
    let mut palette = theme();
    palette[7] = "#ffffff".to_owned();
    palette.push("#000000".to_owned());
    palette
}

#[test]
fn italic_underline_and_strikeout_become_tags() {
    for (attrs, tag) in [
        (Attrs::ITALIC, "i"),
        (Attrs::UNDERLINE, "u"),
        (Attrs::STRIKEOUT, "s"),
    ] {
        assert_eq!(
            styled(with(attrs), &[]),
            format!("<{tag}>x&nbsp;y</{tag}>"),
            "{attrs:?}"
        );
    }
}

#[test]
fn a_background_colour_is_drawn() {
    let style = Style {
        bg: Colour::Ansi(1),
        ..Style::default()
    };

    assert_eq!(
        styled(style, &console_theme()),
        "<span style=\"background-color:#000001\">x&nbsp;y</span>"
    );
}

#[test]
fn inverse_swaps_the_colours() {
    let swapped = Style {
        fg: Colour::Ansi(2),
        bg: Colour::Ansi(1),
        attrs: Attrs::INVERSE,
    };

    assert_eq!(
        styled(swapped, &console_theme()),
        "<span style=\"background-color:#000002\"><font color=\"#000001\">x&nbsp;y</font></span>"
    );
    assert_eq!(
        styled(with(Attrs::INVERSE), &console_theme()),
        "<span style=\"background-color:#ffffff\"><font color=\"#000000\">x&nbsp;y</font></span>",
        "default colours swap the theme text and background"
    );
}

#[test]
fn hidden_text_keeps_its_width_but_not_its_letters() {
    assert_eq!(styled(with(Attrs::HIDDEN), &[]), "&nbsp;&nbsp;&nbsp;");
}

#[test]
fn faint_text_is_mixed_with_the_background() {
    let faint = Style {
        fg: Colour::Rgb(200, 100, 0),
        attrs: Attrs::FAINT,
        ..Style::default()
    };

    assert_eq!(
        styled(faint, &console_theme()),
        "<font color=\"#643200\">x&nbsp;y</font>"
    );
    assert_eq!(
        styled(with(Attrs::FAINT), &console_theme()),
        "<font color=\"#7f7f7f\">x&nbsp;y</font>",
        "the default text colour dims too"
    );
}

#[test]
fn indexed_colours_past_the_theme_use_the_cube_and_the_grey_ramp() {
    for (index, color) in [
        (196, "#ff0000"),
        (16, "#000000"),
        (110, "#87afd7"),
        (231, "#ffffff"),
        (232, "#080808"),
        (255, "#eeeeee"),
        (15, "#000007"),
    ] {
        assert_eq!(
            html(
                vec![span(Colour::Indexed(index), Attrs::default(), "x")],
                &theme()
            ),
            format!("<font color=\"{color}\">x</font>"),
            "{index}"
        );
    }
}
