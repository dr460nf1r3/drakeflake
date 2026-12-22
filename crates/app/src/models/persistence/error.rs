use std::fmt;

use drakeflake_flake::PlaceError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersistError {
    UnknownKind { kind: String, reason: String },
    NotLoaded,
    NoUser,
    UnknownHome(String),
    Place(PlaceError),
}

impl fmt::Display for PersistError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownKind { kind, reason } => write!(
                f,
                "\"{}\" is not a kind of entry: {reason}",
                kind.escape_debug()
            ),
            Self::NotLoaded => f.write_str("The impermanence module is not loaded"),
            Self::NoUser => f.write_str("No user is selected"),
            Self::UnknownHome(user) => write!(f, "The home folder of {user} is not known"),
            Self::Place(error) => error.fmt(f),
        }
    }
}
