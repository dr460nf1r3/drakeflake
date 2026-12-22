use std::time::Instant;

use drakeflake_fleet::Reach;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// No hive is known: no flake is loaded yet, or the loaded one has no `colmenaHive`.
    #[default]
    Absent,
    Loading,
    Ready,
    Failed,
}

/// The last check of one node. Kept in memory only, so a restart starts without status.
#[derive(Debug)]
pub struct Checked {
    pub reach: Reach,
    pub at: i64,
    pub started: Instant,
}
