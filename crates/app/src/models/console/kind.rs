/// What `switch-to-configuration` says on every activation until the next reboot.
const NO_INHIBITORS: &str = "Not checking switch inhibitors";

/// How the Console marks a line: a coloured bar and a text colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    Plain,
    Command,
    Error,
    Ok,
}

impl LineKind {
    /// The prefixes match the app's own English messages and the programs it runs, which are not translated.
    pub fn of(text: &str) -> Self {
        let lower = text.to_lowercase();

        if text.starts_with("$ ") {
            Self::Command
        } else if text.starts_with(NO_INHIBITORS) {
            Self::Plain
        } else if lower.starts_with("error")
            || lower.contains(" error:")
            || ["Failed", "Not ", "Cannot ", "Invalid "]
                .iter()
                .any(|prefix| text.starts_with(prefix))
        {
            Self::Error
        } else if ["Finished successfully", "Saved ", "Restored "]
            .iter()
            .any(|prefix| text.starts_with(prefix))
        {
            Self::Ok
        } else {
            Self::Plain
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Command => "command",
            Self::Error => "error",
            Self::Ok => "ok",
        }
    }
}

/// A prompt the answer bar already shows, so its echo in the log only repeats it.
pub fn is_prompt_line(text: &str, asked: &[String]) -> bool {
    let line = text.trim();

    (line.to_lowercase().contains("password") && line.ends_with(':'))
        || has_yes_no_marker(line)
        || asked.iter().any(|core| line.contains(core.as_str()))
}

/// What a line says about a running program. `None` for blank lines and for the frame of nom's tree.
pub fn progress_of(text: &str) -> Option<&str> {
    let line = text.trim();
    let inside = line.trim_start_matches(['┃', ' ']);

    (!inside.is_empty() && !line.starts_with(['┏', '┣', '┗'])).then_some(inside)
}

/// `(y/n)` or `[Y/n]`, with any spacing inside the brackets.
fn has_yes_no_marker(line: &str) -> bool {
    let chars: Vec<char> = line
        .chars()
        .filter(|letter| !letter.is_whitespace())
        .map(|letter| letter.to_ascii_lowercase())
        .collect();

    chars
        .windows(5)
        .any(|window| matches!(window, ['(' | '[', 'y', '/', 'n', ')' | ']']))
}
