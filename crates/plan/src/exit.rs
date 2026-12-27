//! The helper never returns pkexec's own codes, so a code says who ended the run.

pub const USAGE: u8 = 2;
pub const REFUSED: u8 = 3;
pub const IO: u8 = 4;
pub const TOOL: u8 = 5;
/// The user did not keep the new system, so the previous one runs again.
pub const WENT_BACK: u8 = 6;
/// pkexec(1): the user dismissed the authentication dialog.
pub const PKEXEC_DISMISSED: u8 = 126;
/// pkexec(1): not authorized, or an error occurred.
pub const PKEXEC_NOT_AUTHORIZED: u8 = 127;
