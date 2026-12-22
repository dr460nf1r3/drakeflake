/// One word for a POSIX shell, which reads everything between single quotes literally.
#[must_use = "the quoted word is only built"]
pub fn shell_quote(word: &str) -> String {
    format!("'{}'", word.replace('\'', r"'\''"))
}

/// The command line a node's login shell runs. `ssh` joins words with spaces and the remote shell
/// splits them again, so every word is quoted here and the result is passed as one argument.
#[must_use = "the command line is only built"]
pub fn remote_command<'a>(words: impl IntoIterator<Item = &'a str>) -> String {
    words
        .into_iter()
        .map(shell_quote)
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests;
