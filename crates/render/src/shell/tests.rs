use super::{shell_quote, shell_word};

#[test]
fn a_quote_in_a_word_ends_and_opens_the_quotes() {
    assert_eq!(shell_quote("it's"), r"'it'\''s'");
    assert_eq!(shell_quote(""), "''");
}

#[test]
fn only_words_that_a_shell_would_change_get_quotes() {
    assert_eq!(shell_word("/a/b-c.d"), "/a/b-c.d");
    assert_eq!(shell_word(".#host"), "'.#host'");
    assert_eq!(shell_word("a b"), "'a b'");
    assert_eq!(shell_word("$HOME"), "'$HOME'");
    assert_eq!(shell_word(""), "''");
}
