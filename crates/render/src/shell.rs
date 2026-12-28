/// One word for a POSIX shell, which reads everything between single quotes literally.
#[must_use = "the quoted word is only built"]
pub fn shell_quote(word: &str) -> String {
    format!("'{}'", word.replace('\'', r"'\''"))
}

/// Like `shell_quote`, but a word that no shell reads in another way stays without quotes.
#[must_use = "the word is only built"]
pub fn shell_word(word: &str) -> String {
    let is_plain = !word.is_empty()
        && word
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ",._/:@=+-".contains(ch));

    if is_plain {
        word.to_owned()
    } else {
        shell_quote(word)
    }
}

#[cfg(test)]
mod tests;
