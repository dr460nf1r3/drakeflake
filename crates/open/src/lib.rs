//! How the tray and KRunner ask the open window for a page, without starting a second one.

mod launch;
mod request;
mod section;
mod socket;

pub use launch::{open_manager, reap, spawn_detached};
pub use request::{BadName, OpenOption, OpenPackage, OpenRequest};
pub use section::{Section, UnknownSection};
pub use socket::{Listener, listen};

/// Names the page a started app opens first.
pub const SECTION_VAR: &str = "DRAKEFLAKE_SECTION";
/// Names the saved target a started app loads.
pub const TARGET_VAR: &str = "DRAKEFLAKE_TARGET";
/// Names the specialisation a started app offers to switch to.
pub const SPECIALISATION_VAR: &str = "DRAKEFLAKE_SPECIALISATION";
/// Names the option a started app shows.
pub const OPTION_VAR: &str = "DRAKEFLAKE_OPTION";
/// Names the package a started app shows.
pub const PACKAGE_VAR: &str = "DRAKEFLAKE_PACKAGE";
/// Names the user whose Home Manager options the option belongs to.
pub const HOME_USER_VAR: &str = "DRAKEFLAKE_HOME_USER";
