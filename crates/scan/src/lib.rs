mod error;
mod kept;
mod mounts;
mod scan;
mod trim;
mod walk;

#[cfg(test)]
mod tests;

pub use error::ScanError;
pub use kept::{Kept, child_path, without_kept};
pub use mounts::{MountSource, mount_points, mount_source, root_file_system};
pub use scan::scan;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanLimits {
    pub(crate) depth: usize,
    pub(crate) per_dir: usize,
    pub(crate) nodes: usize,
    /// Bounds the memory a directory with millions of entries can use.
    pub(crate) visit_per_dir: usize,
    pub(crate) visit_total: usize,
}

impl Default for ScanLimits {
    fn default() -> Self {
        Self {
            depth: 8,
            per_dir: 200,
            nodes: 20_000,
            visit_per_dir: 200_000,
            visit_total: 1_000_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    Dir,
    File,
    Link,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanNode {
    pub name: String,
    pub kind: EntryKind,
    pub size: u64,
    pub files: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Self>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub hidden: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub denied: bool,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if passes a reference"
)]
const fn is_zero(value: &u64) -> bool {
    *value == 0
}
