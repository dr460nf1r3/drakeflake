use crate::hub::{Mailbox, Mailboxes, OptionsMsg};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum View {
    #[default]
    Search,
    Configured,
    Home,
    Tree,
    HomeTree,
}

impl View {
    pub(super) const fn is_tree(self) -> bool {
        matches!(self, Self::Tree | Self::HomeTree)
    }

    pub const fn mailbox(self, mail: &Mailboxes) -> &Mailbox<OptionsMsg> {
        match self {
            Self::Search => &mail.options,
            Self::Configured => &mail.configured,
            Self::Home => &mail.home,
            Self::Tree => &mail.tree,
            Self::HomeTree => &mail.home_tree,
        }
    }
}
