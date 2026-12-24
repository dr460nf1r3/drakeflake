use std::time::Instant;

use drakeflake_fleet::Reach;

use crate::hub::fleet::Pending;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The flake is still loading, so whether it has a hive is not known.
    #[default]
    Unknown,
    /// The loaded flake has no `colmenaHive`.
    Absent,
    Loading,
    Ready,
    Failed,
}

/// The last check of one node. Kept in memory only, so a restart starts without status.
#[derive(Debug)]
pub struct Checked {
    pub reach: Reach,
    pub pending: Option<Pending>,
    pub at: i64,
    pub started: Instant,
}
