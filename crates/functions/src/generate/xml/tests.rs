use super::*;

#[derive(Clone, Copy)]
enum Numeric {
    Hex,
    Decimal,
}

fn escape(text: &str, numeric: Numeric) -> String {
    text.chars()
        .map(|ch| match ch {
            '&' => "&amp;".to_owned(),
            '<' => "&lt;".to_owned(),
            '>' => "&gt;".to_owned(),
            '"' => "&quot;".to_owned(),
            '\'' => "&apos;".to_owned(),
            plain if plain.is_ascii_alphanumeric() => plain.to_string(),
            other => match numeric {
                Numeric::Hex => format!("&#x{:x};", u32::from(other)),
                Numeric::Decimal => format!("&#{};", u32::from(other)),
            },
        })
        .collect()
}

#[test]
fn an_attribute_reads_back_every_escaped_text() {
    let texts = [
        "",
        "a",
        "a & b",
        "<tag attr=\"x\">",
        "it's",
        "ü\n\t",
        "&amp;",
        "\u{1f980};",
    ];

    for text in texts {
        for numeric in [Numeric::Hex, Numeric::Decimal] {
            let escaped = escape(text, numeric);
            let element = parse(&format!("<string value=\"{escaped}\" />")).unwrap();

            assert_eq!(element.attribute("value"), Some(text), "{escaped}");
        }
    }
}
