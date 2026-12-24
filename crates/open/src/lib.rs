//! How the tray asks the open window for a page or a saved target, without starting a second one.

mod request;
mod socket;

pub use request::{OpenRequest, Section, UnknownSection};
pub use socket::{Listener, listen, send};

/// Names the page a started app opens first.
pub const SECTION_VAR: &str = "DRAKEFLAKE_SECTION";
/// Names the saved target a started app loads.
pub const TARGET_VAR: &str = "DRAKEFLAKE_TARGET";
/// Names the specialisation a started app offers to switch to.
pub const SPECIALISATION_VAR: &str = "DRAKEFLAKE_SPECIALISATION";
