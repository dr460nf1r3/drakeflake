use core::fmt;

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

/// `Display` shows the place error's message, so its cause comes next in the chain.
impl core::error::Error for PersistError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Place(error) => error.source(),
            Self::UnknownKind { kind: _, reason: _ }
            | Self::NotLoaded
            | Self::NoUser
            | Self::UnknownHome(_) => None,
        }
    }
}
