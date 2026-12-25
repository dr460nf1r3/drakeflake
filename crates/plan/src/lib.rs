//! The root helper links only this crate, so rendering and evaluation stay out of it.

pub mod exit;
pub mod guard;

mod customise;
mod flake_module;
mod header;
mod more_packages;
mod option;
mod plan;
mod refusal;
mod resolve;
mod root;
mod source;

mod state;
mod syntax;
mod target;
mod unique;

#[cfg(test)]
mod tests;

pub use customise::{
    Argument, ArgumentName, BadName, CustomScope, Customisation, Extra, Patch, PatchName,
};
pub use flake_module::{FlakeModule, ModuleOutput};
pub use header::{
    FILE_NAME, HEADER, HEADER_SCAN_LINES, STATE_PREFIX, has_generated_header, header_line,
};
pub use more_packages::{EVERY_UNFREE, UNFREE_LIST};
pub use option::{InputMode, ManagedOption, Priority, UnknownMode, UnknownPriority};
pub use plan::{MAX_PLAN_FILES, ValidatedPlan, WritePlan};
pub use refusal::Refusal;
pub use resolve::{resolve_parent, split_file_path};
pub use root::find_flake_root;
pub use source::{BadSource, Channel, Commit, ModulePath, Origin, Pin, PinnedPackage, SourceHash};
pub use state::{ManagedState, StateError};
pub use syntax::{
    PARSER, Parser, SYNTAX_CHECK_TIMEOUT, SyntaxError, SyntaxRun, SyntaxRunError, check_syntax,
    check_syntax_with,
};
pub use target::{
    check_overwritable_at, check_removable_at, check_write_content, check_write_target,
};
pub use unique::next_serial;
