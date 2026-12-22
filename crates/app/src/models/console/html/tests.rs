use super::*;

#[test]
fn colours_become_spans() {
    assert_eq!(ansi_to_html("plain <b>", &[]), "plain&nbsp;&lt;b&gt;");
    assert_eq!(
        ansi_to_html("\u{1b}[1;32mok\u{1b}[0m done", &[]),
        "<font color=\"#27ae60\"><b>ok</b></font>&nbsp;done"
    );
    assert_eq!(ansi_to_html("\u{1b}[2Kline", &[]), "line");
    let theme: Vec<String> = (0_u8..8_u8).map(|index| format!("#00000{index}")).collect();
    assert_eq!(
        ansi_to_html("\u{1b}[31mred\u{1b}[0m", &theme),
        "<font color=\"#000001\">red</font>"
    );
}

#[test]
fn palette_entries_outside_hex_colours_fall_back() {
    let theme = vec!["\"><img src=\"https://example.org/x\">".to_owned()];

    assert_eq!(
        ansi_to_html("\u{1b}[31mred\u{1b}[0m", &theme),
        "<font color=\"#da4453\">red</font>"
    );
}

#[test]
fn extended_colours_and_resets_map_to_basic_tags() {
    let mut theme: Vec<String> = (0_i32..8_i32)
        .map(|index| format!("#00000{index}"))
        .collect();

    theme[2] = String::new();

    for (text, html) in [
        ("\u{1b}[38;5;9mx", "<font color=\"#000001\">x</font>"),
        ("\u{1b}[38;2;255;0;0mx", "<font color=\"#000007\">x</font>"),
        ("\u{1b}[38mx", "x"),
        ("\u{1b}[94mx", "<font color=\"#000004\">x</font>"),
        ("\u{1b}[32mx", "<font color=\"#27ae60\">x</font>"),
        ("\u{1b}[1mb\u{1b}[22mn", "<b>b</b>n"),
        (
            "\u{1b}[1;31mx\u{1b}[39my",
            "<font color=\"#000001\"><b>x</b></font><b>y</b>",
        ),
        ("a & b\u{7}\t", "a&nbsp;&amp;&nbsp;b"),
        ("\u{1b}[mx", "x"),
        ("\u{1b}[48;5;32mx", "x"),
        (
            "\u{1b}[48;2;0;32;0;31mx",
            "<font color=\"#000001\">x</font>",
        ),
        ("\u{1b}[48;5;1;32mx", "<font color=\"#27ae60\">x</font>"),
    ] {
        assert_eq!(ansi_to_html(text, &theme), html, "{text:?}");
    }
}

#[test]
fn every_angle_bracket_left_opens_one_of_the_own_tags() {
    const FRAGMENTS: [&str; 10] = [
        "<",
        ">",
        "<script>",
        "&",
        "x",
        "\u{1b}[1;31m",
        "\u{1b}[38;5;9m",
        "\u{1b}[0m",
        "\u{1b}[",
        "\u{1b}",
    ];
    const TAGS: [&str; 4] = ["<font color=\"#", "</font>", "<b>", "</b>"];

    let theme = vec!["\"><img src=x>".to_owned(), "#123".to_owned()];

    for first in FRAGMENTS {
        for second in FRAGMENTS {
            for third in FRAGMENTS {
                let text = format!("{first}{second}{third}");
                let html = ansi_to_html(&text, &theme);

                for (at, _) in html.match_indices('<') {
                    let rest = html.get(at..).unwrap_or_default();
                    assert!(
                        TAGS.iter().any(|tag| rest.starts_with(tag)),
                        "{text:?} gave {html:?}"
                    );
                }
            }
        }
    }
}
