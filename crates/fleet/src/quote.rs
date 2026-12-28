use drakeflake_render::shell_quote;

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
