use core::fmt;

/// A login that never appears in a log, an argument or an error.
#[derive(Clone, PartialEq, Eq)]
pub struct Token(String);

impl Token {
    /// Refuses what could end the quoted value and add options to curl's configuration.
    #[must_use = "only builds the token"]
    pub fn new(text: &str) -> Option<Self> {
        let valid = !text.is_empty()
            && text
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'));

        valid.then(|| Self(text.to_owned()))
    }

    /// For the standard input of curl, since arguments show in the process list.
    pub(crate) fn curl_config(&self) -> String {
        format!("header = \"Authorization: Bearer {}\"\n", self.0)
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(…)")
    }
}
