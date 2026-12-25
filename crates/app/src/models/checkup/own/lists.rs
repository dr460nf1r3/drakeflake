use drakeflake_exec::CancelToken;
use serde_json::{Value, json};

use super::OwnFiles;
use crate::hub::ownfiles::{ListChange, ListEdit, ListPlaces, ListQuery, OwnFileError, Request};

/// The package lists of the files, for one package.
#[derive(Default)]
pub struct Lists {
    query: Option<ListQuery>,
    looking: Option<CancelToken>,
    found: ListPlaces,
    error: String,
}

impl Lists {
    pub fn found(&mut self, query: &ListQuery, result: Result<ListPlaces, OwnFileError>) {
        let is_cancelled = result.as_ref().is_err_and(OwnFileError::is_cancelled);

        if is_cancelled || self.query.as_ref() != Some(query) {
            log::debug!("dropping the lists for {}", query.attr);
            return;
        }

        self.looking = None;

        match result {
            Ok(found) => self.found = found,
            Err(error) => self.error = error.to_string(),
        }
    }

    pub fn view(&self) -> Value {
        json!({
            "looking": self.looking.is_some(),
            "places": self.found.places,
            "elsewhere": self.found.elsewhere,
            "error": self.error,
        })
    }
}

impl OwnFiles {
    /// `places` are written like those of the staged packages.
    pub fn look_for_lists(&mut self, attr: String, places: Vec<String>, add: bool) {
        if let Some(token) = self.lists.looking.take() {
            token.cancel();
        }

        let query = ListQuery {
            attr: attr.into(),
            edit: if add { ListEdit::Add } else { ListEdit::Remove },
            places,
        };

        self.lists = Lists {
            looking: Some(self.hub.look_for_lists(query.clone())),
            query: Some(query),
            ..Lists::default()
        };
    }

    pub fn plan_list(&mut self, option: String, file: String) {
        if let Some(query) = self.lists.query.clone() {
            self.request(Request::List(ListChange {
                query,
                option: option.into(),
                file,
            }));
        }
    }
}

#[cfg(test)]
mod tests;
