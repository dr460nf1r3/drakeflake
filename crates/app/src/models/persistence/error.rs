use drakeflake_flake::PlaceError;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PersistError {
    #[error("\"{}\" is not a kind of entry: {reason}", .kind.escape_debug())]
    UnknownKind { kind: String, reason: String },
    #[error("The impermanence module is not loaded")]
    NotLoaded,
    #[error("No user is selected")]
    NoUser,
    #[error("The home folder of {0} is not known")]
    UnknownHome(String),
    #[error(transparent)]
    Place(PlaceError),
}
