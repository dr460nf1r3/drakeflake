use std::sync::Arc;

use serde_json::{Value, json};

use crate::hub::ownfiles::{ListChange, ListEdit, ListPlaces, ListQuery, OwnFileError};
use crate::hub::{Hub, Reply, Request, ownfiles};

/// The package lists of the files, for one package.
#[derive(Default)]
pub struct Lists {
    query: Option<ListQuery>,
    looking: Request,
    found: ListPlaces,
}

impl Lists {
    pub fn look(&mut self, hub: &Arc<Hub>, attr: String, places: Vec<String>, add: bool) {
        let query = ListQuery {
            attr: attr.into(),
            edit: if add { ListEdit::Add } else { ListEdit::Remove },
            places,
        };

        self.looking
            .ask((), ownfiles::look_for_lists(hub, query.clone()));
        self.query = Some(query);
        self.found = ListPlaces::default();
    }

    pub fn change(&self, option: String, file: String) -> Option<ListChange> {
        Some(ListChange {
            query: self.query.clone()?,
            option: option.into(),
            file,
        })
    }

    pub fn found(&mut self, reply: Reply<ListPlaces, OwnFileError>) {
        if let Some(found) = self.looking.answer(reply) {
            self.found = found;
        }
    }

    pub fn view(&self) -> Value {
        json!({
            "looking": self.looking.is_running(),
            "places": self.found.places,
            "elsewhere": self.found.elsewhere,
            "error": self.looking.error(),
        })
    }
}

#[cfg(test)]
pub mod tests;
