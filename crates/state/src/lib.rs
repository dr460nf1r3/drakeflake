//! The settings DrakeFlake manages, as the state line of the entry file keeps them.

mod customise;
mod flake_module;
mod more_packages;
mod option;
mod repo;
mod source;
mod state;

#[cfg(test)]
mod tests;

pub use customise::{
    Argument, ArgumentName, BadName, CustomScope, Customisation, Extra, Patch, PatchName,
    SourceChange, SourceRef, Upstream,
};
pub use flake_module::{FlakeModule, ModuleOutput};
pub use more_packages::{EVERY_UNFREE, UNFREE_LIST};
pub use option::{InputMode, ManagedOption, Priority, UnknownMode, UnknownPriority};
pub use repo::Repo;
pub use source::{
    BadSource, Channel, Commit, ModulePath, Origin, Pin, PinnedPackage, SourceHash, Tag, Version,
};
pub use state::{ManagedState, StateError};
