use core::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutRuleError {
    NotAnOptionPath(String),
    NotRelative(String),
    BadCharacters(String),
}

impl fmt::Display for LayoutRuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAnOptionPath(prefix) => write!(f, "\"{prefix}\" is not an option path"),
            Self::NotRelative(file) => write!(f, "\"{file}\" must be a relative file name"),
            Self::BadCharacters(file) => write!(
                f,
                "\"{file}\" may only use letters, digits, '.', '_', '-' and '/'"
            ),
        }
    }
}

impl core::error::Error for LayoutRuleError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RulesTextError {
    MissingEquals { line: usize },
    Rule { line: usize, error: LayoutRuleError },
}

impl fmt::Display for RulesTextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingEquals { line } => write!(f, "line {line}: expected `prefix = file.nix`"),
            Self::Rule { line, error } => write!(f, "line {line}: {error}"),
        }
    }
}

impl core::error::Error for RulesTextError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::MissingEquals { line: _ } => None,
            Self::Rule { line: _, error } => Some(error),
        }
    }
}
