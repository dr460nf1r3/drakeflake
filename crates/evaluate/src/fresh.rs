use core::str::FromStr;

/// An answer Nix just gave. The cache stores it as it came.
#[derive(Debug)]
pub struct Fresh<T> {
    text: String,
    parsed: T,
}

impl<T> Fresh<T> {
    #[must_use = "only borrows the answer"]
    pub const fn parsed(&self) -> &T {
        &self.parsed
    }

    #[must_use = "the answer is the reason to evaluate"]
    pub fn into_parsed(self) -> T {
        self.parsed
    }

    pub(crate) fn read<E>(
        text: String,
        parse: impl FnOnce(&str) -> Result<T, E>,
    ) -> Result<Self, E> {
        parse(&text).map(|parsed| Self { text, parsed })
    }

    pub(crate) fn text(&self) -> &str {
        &self.text
    }
}

impl<T: FromStr> FromStr for Fresh<T> {
    type Err = T::Err;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::read(text.to_owned(), T::from_str)
    }
}
