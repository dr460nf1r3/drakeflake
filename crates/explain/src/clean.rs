const ESCAPE: char = '\u{1b}';
const BELL: char = '\u{7}';

/// The line as a terminal shows it at the end, without colours and without what was overwritten.
#[must_use = "only builds the text"]
pub fn clean_line(raw: &str) -> String {
    let line = raw.trim_end_matches(['\r', '\n']);
    let shown = line.rsplit_once('\r').map_or(line, |(_, last)| last);

    let mut chars = shown.chars();
    let mut text = String::with_capacity(shown.len());

    while let Some(char) = chars.next() {
        match char {
            ESCAPE => skip_sequence(&mut chars),
            '\t' => text.push(char),
            _ if char.is_control() => {}
            _ => text.push(char),
        }
    }

    text.truncate(text.trim_end().len());
    text
}

fn skip_sequence(chars: &mut core::str::Chars<'_>) {
    match chars.next() {
        Some('[') => {
            chars.find(|char| ('\u{40}'..='\u{7e}').contains(char));
        }
        Some(']') => {
            let mut last = ' ';

            chars.find(|char| {
                let ends = *char == BELL || (last == ESCAPE && *char == '\\');
                last = *char;
                ends
            });
        }
        Some(_) | None => {}
    }
}
