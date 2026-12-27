//! colmena argv, its output and the checks on everything a hive or a node hands back.

mod alerts;
mod bootstrap;
mod checks;
mod colmena;
mod deploy;
mod error;
mod exec;
mod expected;
mod guard;
mod health;
mod journal;
mod node;
mod progress;
mod quote;
mod review;
mod rollback;
mod room;
mod runs;
mod ssh;
mod status;
mod summary;
mod target;
#[cfg(test)]
mod testing;
mod units;
mod upkeep;
mod verdict;
mod version;

pub use alerts::{Alerts, Observed};
pub use bootstrap::{
    Bootstrap, BootstrapOptions, BootstrapTarget, DEFAULT_SSH_PORT, HardwareConfig,
    NIXOS_ANYWHERE_ENV, Network, PerRun, Phase, bootstrap_args, is_local_target,
};
pub use checks::{NodeName, StorePath};
pub use colmena::{COLMENA_ENV, Colmena, StatusRequest, local_status};
pub use deploy::{BuildOnTarget, Choice, DeployOptions, Goal};
pub use drakeflake_units::{Cut, UnitName};
pub use error::FleetError;
pub use expected::{Expected, InSync};
pub use guard::{GuardAnswer, GuardRequest, GuardStep};
pub use health::{Health, Unhealthy, health};
pub use journal::{Journal, JournalRequest};
pub use node::{Broken, Node, drop_shared_host_names, parse_nodes};
pub use progress::{NodeProgress, Progress, RunEnd, Skipped};
pub use quote::shell_quote;
pub use review::{BuiltOn, NotComparable, RemoteDiff, Review, Systems as ReviewSystems, review};
pub use rollback::{
    RollbackEnd, RollbackGoal, RollbackRecord, RollbackRecords, WrittenBy, rollback_args,
    rollback_end,
};
pub use room::{BuiltSystem, Finding, NodeRoom, RoomRequest, Space, findings};
pub use runs::{Activation, ApplyRun, NodeOptions, apply_runs};
pub use ssh::{SSH_CONFIG_ENV, ssh_config, usable_config_path};
pub use status::{Escalation, NodeStatus, Reach, Reboot, TestLive};
pub use target::SshTarget;
pub use units::UnitChanges;
pub use upkeep::{UpkeepStep, freed};
pub use verdict::{Effect, Verdict};
pub use version::{MINIMUM, Version};
