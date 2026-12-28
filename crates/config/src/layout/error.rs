use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum LayoutRuleError {
    #[error("\"{0}\" is not an option path")]
    NotAnOptionPath(String),
    #[error("\"{0}\" must be a relative file name")]
    NotRelative(String),
    #[error("\"{0}\" may only use letters, digits, '.', '_', '-' and '/'")]
    BadCharacters(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RulesTextError {
    #[error("line {line}: expected `prefix = file.nix`")]
    MissingEquals { line: usize },
    #[error("line {line}: {error}")]
    Rule {
        line: usize,
        #[source]
        error: LayoutRuleError,
    },
}
