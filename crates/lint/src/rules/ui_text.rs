use tree_sitter::Node;

use super::excerpt;
use crate::finding::Finding;
use crate::rule::Rule;
use crate::source::{Lang, Source};

const RENAMED: &[&str] = &["Check Again", "Read Again", "Reload", "Scan Now"];

/// Their `text` is a title. `IconButton` shows it only as a tooltip.
const TITLED: &[&str] = &["Action", "Button", "LabelButton", "MenuItem", "ToolButton"];
const SENTENCES: &[&str] = &["CheckBox", "Switch", "SwitchDelegate"];

/// Words a title keeps in lower case.
const SMALL: &[&str] = &[
    "a", "an", "and", "as", "at", "but", "by", "for", "from", "in", "into", "nor", "of", "on",
    "or", "per", "the", "to", "via", "vs", "with",
];
/// Programs, files and formats whose own names are in lower case.
const LOWER_NAMES: &[&str] = &[
    "colmena", "deadnix", "direnv", "git", "kexec", "nh", "nixpkgs", "sops", "statix", "vulnix",
];
/// Names a sentence keeps in upper case.
const UPPER_NAMES: &[&str] = &[
    "Console", "Fleet", "Flatpak", "Home", "Manager", "Nix", "Plasma",
];

const ELLIPSIS: char = '…';

struct Label<'t> {
    property: &'t str,
    control: &'t str,
}

pub fn check(source: &Source<'_>) -> Vec<Finding> {
    if source.lang == Lang::Rust {
        return Vec::new();
    }

    source
        .nodes_of_kind("call_expression")
        .into_iter()
        .filter_map(|call| {
            let string = translated(source, call)?;
            let text = source.node_text(string).trim_matches('"');
            let (problem, fix) = problem(text, label(source, call).as_ref())?;

            Some(Finding::new(
                string.start_position(),
                Rule::UiText,
                format!("`{}` {problem}.", excerpt(text)),
                fix,
            ))
        })
        .collect()
}

fn translated<'t>(source: &Source<'t>, call: Node<'t>) -> Option<Node<'t>> {
    let index = match source.node_text(call.child_by_field_name("function")?) {
        "qsTr" => 0,
        "qsTranslate" => 1,
        _ => return None,
    };

    call.child_by_field_name("arguments")?
        .named_child(index)
        .filter(|argument| argument.kind() == "string")
}

/// The property a text belongs to, unless it is an argument of another call.
fn label<'t>(source: &Source<'t>, call: Node<'t>) -> Option<Label<'t>> {
    let mut property = None;
    let mut node = call;

    while let Some(parent) = node.parent() {
        match parent.kind() {
            "arguments" | "binary_expression" => return None,
            "ui_binding" => property = Some(source.node_text(parent.named_child(0)?)),
            "ui_object_definition" => {
                let control = source.node_text(parent.child_by_field_name("type_name")?);

                return Some(Label {
                    property: property?,
                    control: control.rsplit('.').next().unwrap_or(control),
                });
            }
            _ => {}
        }

        node = parent;
    }

    None
}

fn problem(text: &str, label: Option<&Label<'_>>) -> Option<(&'static str, &'static str)> {
    if text.contains("...") {
        return Some(("has three dots", "Write `…`."));
    }

    if text.contains("(s)") {
        return Some((
            "leaves the plural to the reader",
            "Write one text for 1 and one for every other count.",
        ));
    }

    if RENAMED.contains(&text) {
        return Some((
            "is another name for a known action",
            "Write `Refresh` for reading again and `Check for …` for a check.",
        ));
    }

    let label = label?;

    if label.property == "placeholderText" && text.ends_with(ELLIPSIS) {
        return Some(("ends in an ellipsis", "End a placeholder without `…`."));
    }

    if label.property != "text" {
        return None;
    }

    // A question is a sentence, and a text that starts with a value or a count names data.
    let sentence = text.ends_with('?') || !text.starts_with(char::is_alphabetic);

    if TITLED.contains(&label.control) && !sentence && !is_title(text) {
        return Some((
            "is not in Title Case",
            "Start each word of a button or a menu entry with a capital, except for short words like `of`.",
        ));
    }

    if SENTENCES.contains(&label.control) && is_shouted(text) {
        return Some((
            "is in Title Case",
            "Start only the first word of a check box or a switch with a capital.",
        ));
    }

    None
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    // A state in brackets is a tag.
    text.split_whitespace()
        .filter(|word| !word.starts_with('('))
        .map(|word| word.trim_matches(|sign: char| !sign.is_alphanumeric() && sign != '%'))
        .filter(|word| word.starts_with(char::is_alphabetic))
        .filter(|word| word.chars().all(char::is_alphabetic))
}

fn is_title(text: &str) -> bool {
    words(text).enumerate().all(|(index, word)| {
        word.contains(char::is_uppercase)
            || LOWER_NAMES.contains(&word)
            || index > 0 && SMALL.contains(&word)
    })
}

/// Whether every word is capitalised, so one name does not count.
fn is_shouted(text: &str) -> bool {
    let mut rest = words(text)
        .skip(1)
        .filter(|word| !SMALL.contains(word) && !UPPER_NAMES.contains(word))
        .peekable();

    rest.peek().is_some() && rest.all(starts_capital)
}

fn starts_capital(word: &str) -> bool {
    let mut letters = word.chars();
    letters.next().is_some_and(char::is_uppercase) && letters.all(char::is_lowercase)
}
