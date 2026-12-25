//! What a package can be built with, and whether it still can.

mod error;
mod package;
mod patch;
mod source;
mod suggest;
mod trial;

pub use crate::error::{PatchError, TrialError};
pub use crate::package::{ArgumentInfo, Kind, OverlayUse, Package};
pub use crate::patch::{MAX_PATCH_BYTES, download_patch, read_patch};
pub use crate::suggest::{Suggestion, suggestions};
pub use crate::trial::{test_file, vanished_arguments, verify};
