//! Row and log text for a failed `colmena eval` or `nix` run. The Console keeps the full output.

/// Characters kept of a summary, so a hostile or huge message cannot flood a row.
pub const SUMMARY_CHARS: usize = 600;
/// Lines that continue an `error:` line, up to the first blank one.
const CONTINUATION_LINES: usize = 4;
/// Lines of the fallback when no line names the error.
const TAIL_LINES: usize = 8;
const ERROR: &str = "error:";
/// How Nix starts a line of its evaluation trace.
const TRACE: char = '…';

/// The cause Nix names: the last `error:` with a message, joined with the lines that continue it
/// up to the first blank line. Nix prints the innermost cause last, and source context or
/// colmena's footer may follow it. A message that starts with a line break, as the one of failed
/// NixOS assertions does, stands below its `error:`.
#[must_use = "only reads the output"]
pub fn error_summary(output: &str) -> Option<String> {
    let lines: Vec<&str> = output.lines().collect();
    let (start, first) = (0..lines.len())
        .rev()
        .find_map(|index| message_at(&lines, index))?;

    let continuation = lines
        .iter()
        .skip(start.saturating_add(1))
        .take_while(|line| !line.trim().is_empty() && !is_noise(line))
        .take(CONTINUATION_LINES)
        .map(|line| line.trim());

    let joined = core::iter::once(first)
        .chain(continuation)
        .collect::<Vec<_>>()
        .join("\n");

    Some(capped(&joined))
}

/// The first line of the message of the `error:` at `index`, and where it stands.
fn message_at<'a>(lines: &[&'a str], index: usize) -> Option<(usize, &'a str)> {
    let message = lines.get(index)?.trim().strip_prefix(ERROR)?.trim();

    if !message.is_empty() {
        return Some((index, message));
    }

    let below = index.saturating_add(1);
    let text = lines.get(below)?.trim();
    let is_message =
        !text.is_empty() && !text.starts_with(TRACE) && !text.starts_with(ERROR) && !is_noise(text);

    is_message.then_some((below, text))
}

/// `error_summary`, else the last lines without colmena's log and footer and without warnings.
#[must_use = "only reads the output"]
pub fn failure_summary(output: &str) -> String {
    error_summary(output).unwrap_or_else(|| {
        let kept: Vec<&str> = output
            .lines()
            .map(str::trim_end)
            .filter(|line| !line.trim().is_empty() && !is_noise(line))
            .collect();

        let start = kept.len().saturating_sub(TAIL_LINES);

        capped(&kept.get(start..).unwrap_or_default().join("\n"))
    })
}

/// colmena's own log lines, its footer with the exit code and backtrace hint, and Nix warnings.
fn is_noise(line: &str) -> bool {
    let line = line.trim();

    ["ERROR", "INFO", "WARN", "warning:"]
        .iter()
        .any(|prefix| line.starts_with(prefix))
        || line.contains("RUST_BACKTRACE")
}

fn capped(text: &str) -> String {
    text.chars()
        .filter(|ch| *ch == '\n' || !ch.is_control())
        .take(SUMMARY_CHARS)
        .collect()
}

#[cfg(test)]
mod tests;
