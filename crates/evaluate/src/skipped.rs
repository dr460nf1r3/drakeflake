use drakeflake_flake::REDUCED_MARKER;

/// One entry of a skip list. The skip files keep the flake's text, where a `~` prefix marks `Reduced`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Skipped {
    /// Kept without the part that fails, such as an option without its documentation.
    Reduced(String),
    Dropped(String),
}

impl Skipped {
    #[must_use = "only reads the name"]
    pub fn name(&self) -> &str {
        match self {
            Self::Reduced(name) | Self::Dropped(name) => name,
        }
    }
}

impl From<&str> for Skipped {
    fn from(entry: &str) -> Self {
        entry.strip_prefix(REDUCED_MARKER).map_or_else(
            || Self::Dropped(entry.to_owned()),
            |name| Self::Reduced(name.to_owned()),
        )
    }
}

#[cfg(test)]
mod tests;
