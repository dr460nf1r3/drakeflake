use std::time::Instant;

use drakeflake_plan::guard::QUESTION;

#[derive(Debug, Default)]
pub struct Offered {
    question: String,
    output: Option<Instant>,
}

impl Offered {
    pub fn is_new(&self, question: &str, output: Instant) -> bool {
        self.question != question || self.output != Some(output)
    }

    pub fn record(&mut self, question: &str, output: Instant) {
        question.clone_into(&mut self.question);
        self.output = Some(output);
    }
}

/// Only asked while the terminal hides what is typed, so a passphrase, a PIN and a translated prompt count too.
pub fn looks_like_secret_prompt(text: &str) -> bool {
    text.trim_end().ends_with([':', '：'])
}

/// ssh repeats its question until it reads the whole word.
pub fn wants_whole_words(text: &str) -> bool {
    text.to_ascii_lowercase().contains("(yes/no")
}

/// The questions of nh. Its error after a no is only the way it stops.
pub fn ends_on_no(text: &str) -> bool {
    choices_start(text).is_some()
        && matches!(
            question_core(text).as_str(),
            "Apply the config?" | "Confirm the cleanup plan?"
        )
}

pub fn looks_like_question(text: &str) -> bool {
    // The safety timer asks this one in a dialog.
    if text.starts_with(QUESTION) {
        return false;
    }

    let lower = text.to_ascii_lowercase();
    lower.ends_with('?') || lower.contains("[y/n]") || lower.contains("(y/n)")
}

pub fn question_core(text: &str) -> String {
    let without_choices = choices_start(text)
        .and_then(|start| text.get(..start))
        .map_or(text, str::trim_end);

    let without_marker = without_choices
        .strip_prefix(['?', '>', '✔', '✓', '×'])
        .map_or(without_choices, str::trim_start);

    without_marker.trim().to_owned()
}

fn choices_start(text: &str) -> Option<usize> {
    text.char_indices()
        .filter(|(_, ch)| matches!(ch, '(' | '['))
        .map(|(start, _)| start)
        .find(|&start| text.get(start + 1..).is_some_and(is_choices))
}

fn is_choices(rest: &str) -> bool {
    let mut chars = rest.chars().filter(|ch| !ch.is_whitespace());
    matches!(
        (chars.next(), chars.next(), chars.next(), chars.next()),
        (Some('y' | 'Y'), Some('/'), Some('n' | 'N'), Some(')' | ']'))
    )
}
