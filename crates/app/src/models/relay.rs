//! Requests between models go through a mailbox here, so no model ever borrows another.

use drakeflake_open::OpenRequest;

use crate::hub::Mailbox;

#[derive(Debug, Default)]
pub struct Relay {
    pub system: Mailbox<SystemNote>,
    pub open: Mailbox<OpenNote>,
}

impl Relay {
    pub fn detach(&self) {
        self.system.detach();
        self.open.detach();
    }
}

/// What the window shows next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenNote {
    AtStart(OpenRequest),
    FromTray(OpenRequest),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemNote {
    Reload,
    TargetSelected,
    LayoutChanged,
}
