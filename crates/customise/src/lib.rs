//! What a package can be built with, and whether it still can.

mod error;
mod package;
mod patch;
mod pull_patch;
mod slow;
mod source;
mod suggest;
mod trial;
mod upstream;
mod versions;

pub use crate::error::{PatchError, SourceError, TrialError};
pub use crate::package::{ArgumentInfo, Kind, OverlayUse, Package};
pub use crate::patch::{MAX_PATCH_BYTES, read_patch};
pub use crate::pull_patch::{FoundPatch, PatchPull, find_patch};
pub use crate::slow::builds_for_hours;
pub use crate::suggest::{Suggestion, suggestions};
pub use crate::trial::{standing, test_file, verify};
pub use crate::upstream::{FetchedSource, PresentSource, SourceRefusal, fetch_source};
pub use crate::versions::{TaggedVersion, find_versions};
