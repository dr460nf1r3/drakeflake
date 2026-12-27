pub mod lock;

mod caches;
mod changed;
mod command;
mod customise;
mod definitions;
mod dev_shells;
mod discover;
mod entries;
mod error;
mod expr;
mod flake_target;
mod foreign;
mod hardware;
mod hive;
mod home_owner;
mod host_files;
mod hosts;
mod image;
mod import_check;
mod index_key;
mod local_host;
mod manual;
mod nix;
mod options;
mod package_lists;
mod package_users;
mod packages;
mod parallel;
mod persistence;
mod policy;
mod pool;
mod prefetch;
mod recheck;
mod secrets;
mod set_options;
mod shard;
mod staged;
mod trace;
mod tree;
mod units;
mod upgrade;
mod values;

pub use caches::{HostCaches, Listed, LocalCaches, Placed, host_caches, local_caches};
pub use changed::{ChangedFlake, ChangedText, Effect};
pub use command::{NIX_FEATURES, Query};
pub use customise::{
    ArgumentFacts, CUSTOMISED_BASE, ChosenPackage, Given, GivenKind, PackageFacts, Rebuilds,
    Standing, UpstreamFacts, customised_file, customised_rebuilds, customised_standing,
    evaluate_customised, fetch_customised, package_facts,
};
pub use definitions::{Definitions, definitions};
pub use dev_shells::{
    DevShell, DevShells, ShellFacts, ShellPackage, check_shell, read_shells, shell_installable,
};
pub use discover::find_system_flakes;
pub use drakeflake_explain::{Fix, Problem};
pub use entries::{Entries, EntryDefinition, entries};
pub use error::{FlakeError, FlakeProblem, HostProblem, LockError};
pub use expr::{EVAL_VERSION, UNDOCUMENTED};
pub use flake_target::{
    SystemKind, Target, folder_ref, git_root, local_flake_dir, normalize_flake, same_flake,
    source_file, source_prefix, store_relative, validate_host,
};
pub use foreign::{BadReference, FlakeReference, Misplaced, Offer, Output, platform, read_offer};
pub use hardware::configured_hardware;
pub use hive::{Hive, colmena_from_input, find_hive, nixos_anywhere_from_input};
pub use home_owner::{HomeOwner, home_owner};
pub use host_files::{HostFiles, host_files};
pub use hosts::{
    Host, HostList, content_hash, fingerprint, fingerprint_from, list_hosts, list_nodes,
};
pub use image::{ImageBuild, ImageFormats, image_build, image_formats};
pub use import_check::{ModuleArgs, lists_file, module_arg_files, module_args};
pub use index_key::{hosts_key, option_index_key};
pub use local_host::{find_host, local_home_names, local_hostname};
pub use manual::build_options_json;
pub use nix::Nix;
pub use options::{
    Group, SkipsOf, Wanted, eval_options_doc, home_manager_users, selected_values, snapshot_values,
    wanted_options_doc,
};
pub use package_lists::{ListDefinition, PackageList, PackageLists, package_lists};
pub use package_users::{PackageUser, package_users};
pub use packages::{
    BuildCause, Packages, build_causes, installed_packages, known_packages, package_index,
    package_meta, package_set_index, package_sets, pinned_versions,
};
pub use persistence::{
    NewPlace, Owner, PersistEntry, PersistKind, PersistPlace, PersistScope, PersistSource,
    PersistedRow, Persistence, PlaceError, PlaceIn, RowState, persisted_rows, persistence,
};
pub use policy::{DefinedIn, PackagePolicy, PkgsSource, Verdict, package_policy};
pub use pool::{Priority, eval_jobs};
pub use prefetch::{Prefetched, PrefetchedLock, prefetch, store_size};
pub use secrets::{DeclaredSecret, Secrets, SopsScope, secrets};
pub use set_options::{Definition, SetOption, set_options};
pub use shard::{OnSkip, REDUCED_MARKER, Skips};
pub use staged::{SystemSource, dry_build, staged_system};
pub use trace::trace;
pub use tree::OptionSource;
pub use units::{UnitDefinition, unit_definitions};
pub use upgrade::{Notice, upgrade_notices};
pub use values::{TypeCheck, check_value, eval_value, eval_values};

#[cfg(test)]
mod integration;
#[cfg(test)]
mod live;
