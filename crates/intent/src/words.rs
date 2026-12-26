const SHORTEST_STEM: usize = 4;

#[derive(Debug, PartialEq, Eq)]
pub struct Word {
    pub text: String,
    pub stem: String,
}

pub fn words_of(text: &str) -> Vec<Word> {
    let lowered = text.to_lowercase().replace(['\'', '’'], "");
    let mut words: Vec<Word> = Vec::new();

    for part in lowered.split(|ch: char| !ch.is_alphanumeric()) {
        let stem = stem(part);

        if !part.is_empty() && !words.iter().any(|word| word.stem == stem) {
            words.push(Word {
                text: part.to_owned(),
                stem,
            });
        }
    }

    words
}

pub fn stems(text: &str) -> Vec<String> {
    words_of(text).into_iter().map(|word| word.stem).collect()
}

/// One form for "game" and "games", "charge" and "charging". It is the start of the word.
fn stem(word: &str) -> String {
    let singular = word
        .strip_suffix('s')
        .filter(|start| start.len() > 2 && !start.ends_with(['s', 'u']))
        .unwrap_or(word);

    without_ending(without_ending(singular, &["ing", "ed"]), &["ie", "y", "e"]).to_owned()
}

fn without_ending<'a>(word: &'a str, endings: &[&str]) -> &'a str {
    endings
        .iter()
        .find_map(|ending| word.strip_suffix(ending))
        .filter(|start| start.chars().count() >= SHORTEST_STEM)
        .unwrap_or(word)
}
