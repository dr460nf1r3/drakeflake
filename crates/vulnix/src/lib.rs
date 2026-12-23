//! Runs vulnix on the running system and keeps its last report and what the user has hidden.

mod error;
mod report;
mod scan;
mod store;

pub use error::VulnixError;
pub use report::{Affected, Finding, Report};
pub use scan::{running_system, scan};
pub use store::{PackageCve, Store};
