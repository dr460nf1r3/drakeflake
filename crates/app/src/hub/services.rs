use super::console::Console;
use super::session::Session;
use super::{CacheRoot, Mailboxes};

#[derive(Clone, Copy)]
pub struct Services<'a> {
    pub session: &'a Session,
    pub console: &'a Console,
    pub mail: &'a Mailboxes,
    pub caches: &'a CacheRoot,
}
