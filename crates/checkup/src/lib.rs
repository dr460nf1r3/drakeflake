//! Leftovers in a flake: unused inputs, second copies of an input, packages listed twice, dead code, lints and settings
//! that change nothing. Each with the text of the file once it is fixed.

mod edit;
mod error;
mod finding;
mod fix;
mod inputs;
mod packages;
mod scope;
mod tools;
mod useless;

pub use drakeflake_edit::Remark;
pub use edit::NewInput;
pub use error::CheckupError;
pub use finding::{Finding, Fix, Kind, Replacement};
pub use fix::{diff, fixed};
pub use inputs::{SourceFile, input_findings, users_of};
pub use packages::package_findings;
pub use tools::{Tool, run_tool};
pub use useless::{Candidate, Reason, Useless, candidates, useless_findings};

/// The file in the flake folder that declares the inputs.
pub const FLAKE_FILE: &str = "flake.nix";
