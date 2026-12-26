//! `docs/src/glossary.md` holds the texts of the script, so the app and the guide never differ.

use std::fs;
use std::path::{Path, PathBuf};

use super::{SCRIPT, has};

const UPDATE: &str = "scripts/glossary-docs.sh";
const MAX_CHARS: usize = 300;
const MAX_SENTENCES: usize = 3;
/// The width of the prose in the guide.
const COLUMNS: usize = 80;

const START: &str = "# Glossary

What the words in the app and in this guide mean. In the app, a small question
mark behind a word shows the same text. To hide the question marks, turn off
**Explain terms** in the [settings](settings.md#appearance).
";
const END: &str = "
## Related

- [Introduction](introduction.md)
- [Frequently asked questions](faq.md)
- [Settings](settings.md)
";

struct Term {
    name: &'static str,
    title: &'static str,
    text: &'static str,
    darwin: Option<&'static str>,
    home: Option<&'static str>,
    guide: Option<&'static str>,
}

impl Term {
    fn texts(&self) -> impl Iterator<Item = &'static str> {
        [Some(self.text), self.darwin, self.home]
            .into_iter()
            .flatten()
    }

    fn section(&self) -> String {
        let mut paragraphs = vec![format!("## {}", self.title), wrapped(self.text)];

        paragraphs.extend(
            [
                ("nix-darwin", self.darwin),
                ("A standalone home", self.home),
            ]
            .into_iter()
            .filter_map(|(kind, text)| Some(wrapped(&format!("**{kind}:** {}", text?)))),
        );

        if let Some(guide) = self.guide {
            paragraphs.push(wrapped(&format!("See [{}]({guide}).", heading_of(guide))));
        }

        format!("\n{}\n", paragraphs.join("\n\n"))
    }
}

fn terms() -> Vec<Term> {
    let mut terms: Vec<Term> = SCRIPT
        .split("case \"")
        .skip(1)
        .map(|entry| {
            let (name, rest) = entry.split_once('"').unwrap();
            let (fields, _) = rest.split_once("};").unwrap();

            let field = |start: &str| {
                let (_, value) = fields.split_once(start)?;
                Some(value.split_once('"').unwrap().0)
            };

            Term {
                name,
                title: field(" title: qsTr(\"").unwrap(),
                text: field(" text: qsTr(\"").unwrap(),
                darwin: field(" darwin: qsTr(\""),
                home: field(" home: qsTr(\""),
                guide: field(" guide: \""),
            }
        })
        .collect();

    terms.sort_by_key(|term| term.title.to_lowercase());
    terms
}

fn guide() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/src")
}

/// The heading that a link of the guide opens.
fn heading_of(link: &str) -> String {
    let (file, anchor) = link.split_once('#').unwrap_or((link, ""));
    let page = fs::read_to_string(guide().join(file)).unwrap();

    page.lines()
        .filter(|line| line.starts_with('#'))
        .map(|line| line.trim_start_matches('#').trim())
        .find(|heading| anchor.is_empty() || anchor_of(heading) == anchor)
        .unwrap_or_else(|| panic!("the guide has no {link}"))
        .to_owned()
}

fn anchor_of(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter(|ch| ch.is_alphanumeric() || matches!(ch, ' ' | '-' | '_'))
        .map(|ch| if ch == ' ' { '-' } else { ch })
        .collect()
}

fn wrapped(text: &str) -> String {
    let mut lines = vec![String::new()];

    for word in text.split(' ') {
        let line = lines.last_mut().unwrap();

        if line.is_empty() {
            line.push_str(word);
        } else if line.chars().count() + 1 + word.chars().count() <= COLUMNS {
            line.push(' ');
            line.push_str(word);
        } else {
            lines.push(word.to_owned());
        }
    }

    lines.join("\n")
}

#[test]
fn the_guide_page_holds_the_texts_of_the_app() {
    let sections: String = terms().iter().map(Term::section).collect();
    let page = format!("{START}{sections}{END}");
    let file = guide().join("glossary.md");

    if std::env::var_os("DRAKEFLAKE_RECORD").is_some() {
        fs::write(&file, page).unwrap();
    } else {
        assert!(
            fs::read_to_string(&file).is_ok_and(|written| written == page),
            "docs/src/glossary.md differs from src/qml/main/glossary.js. Run {UPDATE}"
        );
    }
}

#[test]
fn the_texts_are_short_and_plain() {
    assert!(!SCRIPT.contains('\\'), "the parser here reads no escapes");

    for term in terms() {
        for text in term.texts() {
            let sentences = text.matches(". ").count() + 1;

            assert!(text.ends_with('.'), "{}: {text}", term.name);
            assert!(text.chars().count() <= MAX_CHARS, "{}: {text}", term.name);
            assert!(sentences <= MAX_SENTENCES, "{}: {text}", term.name);
            assert!(!text.contains(';'), "{}: {text}", term.name);
        }
    }
}

#[test]
fn a_term_is_known_by_its_name() {
    assert!(terms().iter().all(|term| has(term.name)));
    assert!(!has("flak") && !has("Flake"));
}
