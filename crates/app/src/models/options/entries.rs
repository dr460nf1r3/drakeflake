mod fields;
mod lists;
mod secrets;

use std::borrow::Cow;

use drakeflake_render::{OptionName, split_option_name};
use drakeflake_store::OptionDecl;
pub(super) use lists::EntryLists;

use super::OptionModel;
use crate::hub::editor::Location;
use crate::hub::entries::Entry;
use crate::hub::{OptionsMsg, entries};

impl OptionModel {
    /// Also for the options of an entry, which the index holds only once for all entries.
    pub(super) fn declaration(&self, name: &OptionName) -> Option<Cow<'_, OptionDecl>> {
        if let Some(option) = self.index.get(name.as_str()) {
            return Some(Cow::Borrowed(option));
        }

        if let Some(option) = self.index.described(name.as_str()) {
            return Some(Cow::Owned(in_entry(name.to_string(), option)));
        }

        self.index.is_entry(name.as_str()).then(|| {
            Cow::Owned(OptionDecl {
                name: name.clone(),
                type_name: "submodule".to_owned(),
                templated: true,
                ..OptionDecl::default()
            })
        })
    }

    pub(super) fn load_entries(&mut self, parent: OptionName) {
        if self.index.entry_parent(parent.as_str()) != Some(parent.as_str())
            || self.hub.target().is_none()
            || self.entries.is_loading(parent.as_str())
        {
            return;
        }

        let (view, asked) = (self.view, parent.clone());
        let ticket = entries::load(&self.hub, parent.clone(), move |mail, reply| {
            view.mailbox(mail).post(OptionsMsg::Entries {
                parent: asked,
                reply,
            });
        });

        self.entries.ask(parent, ticket);
        self.bump();
    }

    /// `None` for an option that belongs to no known entry.
    pub(super) fn entry_locations(&self, name: &OptionName) -> Option<Vec<Location>> {
        let parent = self.index.entry_parent(name.as_str())?;
        let (entry, path) = self.entry_of(parent, name.as_str())?;

        Some(
            entry
                .definitions
                .iter()
                .filter(|definition| definition.paths.iter().any(|set| covers(path, set)))
                .map(|definition| definition.location.clone())
                .collect(),
        )
    }

    /// The entry that `name` belongs to, and the name below it.
    fn entry_of<'a>(&self, parent: &str, name: &'a str) -> Option<(&Entry, &'a str)> {
        self.entries.of(parent)?.entries.iter().find_map(|entry| {
            let path = name.strip_prefix(entry.option.as_str())?;

            path.strip_prefix('.')
                .or_else(|| path.is_empty().then_some(path))
                .map(|below| (entry, below))
        })
    }
}

/// Whether a file that sets `set` thereby sets something of `path`.
fn covers(path: &str, set: &str) -> bool {
    path.is_empty() || split_option_name(set).starts_with(&split_option_name(path))
}

pub(super) fn in_entry(name: String, option: &OptionDecl) -> OptionDecl {
    OptionDecl {
        name: name.into(),
        templated: false,
        ..option.clone()
    }
}
