pub mod lock;

mod command;
mod discover;
mod error;
mod expr;
mod flake_target;
mod hive;
mod hosts;
mod import_check;
mod index_key;
mod manual;
mod nix;
mod options;
mod packages;
mod parallel;
mod persistence;
mod pool;
mod recheck;
mod secrets;
mod shard;
mod tree;
mod upgrade;
mod values;

pub use command::{NIX_FEATURES, Query};
pub use discover::find_system_flakes;
pub use error::{FlakeError, FlakeProblem, HostProblem, LockError};
pub use expr::{EVAL_VERSION, UNDOCUMENTED};
pub use flake_target::{
    SystemKind, Target, folder_ref, local_flake_dir, normalize_flake, same_flake, source_file,
    source_prefix, validate_host,
};
pub use hive::{Hive, colmena_from_input, find_hive, nixos_anywhere_from_input};
pub use hosts::{
    Host, choose_host, content_hash, fingerprint, fingerprint_from, list_hosts, local_hostname,
};
pub use import_check::{lists_file, module_arg_files};
pub use index_key::{hosts_key, option_index_key};
pub use manual::build_options_json;
pub use nix::Nix;
pub use options::{
    Group, SkipsOf, Wanted, eval_options_doc, home_manager_users, selected_values, snapshot_values,
    wanted_options_doc,
};
pub use packages::{
    BuildCause, Packages, build_causes, installed_packages, known_packages, package_index,
    package_meta, package_set_index, package_sets, pinned_versions,
};
pub use persistence::{
    NewPlace, Owner, PersistEntry, PersistKind, PersistPlace, PersistScope, PersistSource,
    PersistedRow, Persistence, PlaceError, PlaceIn, RowState, persisted_rows, persistence,
};
pub use pool::{Priority, eval_jobs};
pub use secrets::{DeclaredSecret, declared_secrets};
pub use shard::{OnSkip, REDUCED_MARKER, Skips};
pub use tree::OptionSource;
pub use upgrade::{Fix, Notice, Problem, upgrade_notices};
pub use values::{TypeCheck, check_value, eval_value, eval_values};

#[cfg(test)]
mod integration;
#[cfg(test)]
mod live;
