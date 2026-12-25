//! Generated and rewritten whole, so user-written Nix is never edited here. The state line lets the next run read back exactly what the app manages.

mod backup;
mod direct;
mod elevated;
mod elevation;
mod error;
mod file_list;
mod git;
mod imports;
mod layout;
mod marker;
mod module;
mod option;
mod paths;
mod render;
mod rendered;
mod source_files;
mod staged;
mod state;
mod string_list;
mod syntax;
mod write;

#[cfg(test)]
mod integration;
#[cfg(test)]
mod tests;

pub use backup::{backup_dir, backup_dir_for, backup_to, staged_dir};
pub use elevation::{Elevation, Prompt, find_elevation};
pub use error::{CustomisedError, FileError};
pub use file_list::listed_parts;
pub use git::{
    Checkout, CheckoutError, Distance, GitState, Head, Upstream, git_state, git_track,
    outside_work_tree, remote_of,
};
pub use imports::is_imported;
pub use layout::{ModuleKind, PACKAGES_PATH};
pub use option::{
    Lines, ManagedOptionExt, OVERRIDE_PRIORITY, RenderedValue, host_scope_allowed, own_value,
};
pub use paths::{
    FOLDER_ENTRY, Superseded, expand_home, is_among, is_inside, managed_path, resolve_existing,
    resolve_managed_path, settings_folder, superseded, superseded_entry,
};
pub use render::{ManagedStateExt, OVERLAYS_PATH, PatchText, customised, module_expression};
pub use rendered::{Rendered, RenderedFile, write_plan};
pub use source_files::{all_files, nix_files};
pub use staged::{
    Allowance, ChangeKey, CheckNeeded, CustomChange, EntryChange, Exception, OptionChange,
    OptionState, Owner, PackageChange, PackageState, Place, PriorityChoices, SettingName,
    SettingsInput, StageError, StagedChanges, StagedSource, StoredStaged, UnknownChangeKey,
    check_key, parse_mode, priority_choices, read_staged, remove_migrated, staged_file, staged_key,
};
pub use state::{load_current_state, load_state};
pub use string_list::{LIST_TYPE, list_input, listed};
pub use syntax::{check_expression, check_syntax};
pub use write::{WriteMethod, write_files};
