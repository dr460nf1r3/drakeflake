#[cfg(test)]
mod tests;

use core::fmt;
use std::borrow::Cow;

use drakeflake_render::render_attr_name;

use super::{PersistEntry, PersistKind, PersistScope, Persistence};
use crate::flake_target::store_relative;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistPlace {
    pub owner: Owner,
    pub storage: String,
    pub kind: PersistKind,
}

/// The list a place belongs to: the system's, or a user's through impermanence or Home Manager.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Owner {
    System,
    User(String),
    Home(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OwnerRef<'a> {
    System,
    User(&'a str),
    Home(&'a str),
}

impl Owner {
    #[must_use = "only reads the scope"]
    pub const fn scope(&self) -> PersistScope {
        match self {
            Self::System => PersistScope::System,
            Self::User(_) => PersistScope::User,
            Self::Home(_) => PersistScope::Home,
        }
    }

    #[must_use = "only reads the user"]
    pub fn user(&self) -> Option<&str> {
        match self {
            Self::System => None,
            Self::User(user) | Self::Home(user) => Some(user),
        }
    }

    fn owner_ref(&self) -> OwnerRef<'_> {
        match self {
            Self::System => OwnerRef::System,
            Self::User(user) => OwnerRef::User(user),
            Self::Home(user) => OwnerRef::Home(user),
        }
    }
}

/// Where a new entry goes: the system lists, or the lists of a user whose home is `folder`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceIn<'a> {
    System,
    Home { user: &'a str, folder: &'a str },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPlace {
    pub place: PersistPlace,
    pub entry: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceError {
    NotPersistable(String),
    NoStorage,
    OutsideHome { path: String, folder: String },
}

impl fmt::Display for PlaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotPersistable(path) => {
                write!(f, "\"{}\" cannot be persisted", path.escape_debug())
            }
            Self::NoStorage => f.write_str("No storage location is selected"),
            Self::OutsideHome { path, folder } => write!(f, "{path} is not in {folder}"),
        }
    }
}

impl core::error::Error for PlaceError {}

impl PersistPlace {
    #[must_use = "only derives the name"]
    pub fn option(&self) -> String {
        option_name(self.owner.owner_ref(), &self.storage, self.kind)
    }
}

impl PersistEntry {
    #[must_use = "only derives the name"]
    pub fn option(&self) -> String {
        option_name(self.owner_ref(), &self.storage, self.kind)
    }

    fn owner_ref(&self) -> OwnerRef<'_> {
        match self.scope {
            PersistScope::System => OwnerRef::System,
            PersistScope::User => OwnerRef::User(&self.user),
            PersistScope::Home => OwnerRef::Home(&self.user),
        }
    }
}

impl Persistence {
    #[must_use = "only builds the places"]
    pub fn places(&self) -> Vec<PersistPlace> {
        // Per storage and kind: the system list, then two lists per user.
        let mut places = Vec::with_capacity(self.storages.len() * 2 * (1 + 2 * self.homes.len()));

        for storage in &self.storages {
            for kind in [PersistKind::Dir, PersistKind::File] {
                let place = |owner: Owner| PersistPlace {
                    owner,
                    storage: storage.clone(),
                    kind,
                };

                places.push(place(Owner::System));

                for user in self.homes.keys() {
                    places.push(place(Owner::User(user.clone())));
                    places.push(place(Owner::Home(user.clone())));
                }
            }
        }

        places
    }

    #[must_use = "only builds the path"]
    pub fn absolute(&self, place: &PersistPlace, entry: &str) -> String {
        match &place.owner {
            Owner::System => entry.to_owned(),
            Owner::User(user) | Owner::Home(user) => {
                let home = self.homes.get(user).map_or_else(
                    || Cow::Owned(format!("/home/{user}")),
                    |home| Cow::Borrowed(home.as_str()),
                );

                format!(
                    "{}/{}",
                    home.trim_end_matches('/'),
                    entry.trim_start_matches('/')
                )
            }
        }
    }

    #[must_use = "only looks the file up"]
    pub fn source_of(&self, entry: &PersistEntry) -> Option<String> {
        self.sources
            .iter()
            .find(|source| {
                source.scope == entry.scope
                    && source.user == entry.user
                    && source.storage == entry.storage
                    && source.entry == entry.entry
            })
            .map(|source| flake_relative(&source.file))
    }

    pub fn new_place(
        &self,
        place_in: PlaceIn<'_>,
        storage: &str,
        path: &str,
        kind: PersistKind,
    ) -> Result<NewPlace, PlaceError> {
        if path.chars().any(char::is_control) || !path.starts_with('/') {
            return Err(PlaceError::NotPersistable(path.to_owned()));
        }

        if storage.is_empty() {
            return Err(PlaceError::NoStorage);
        }

        let PlaceIn::Home { user, folder } = place_in else {
            let place = PersistPlace {
                owner: Owner::System,
                storage: storage.to_owned(),
                kind,
            };

            return Ok(NewPlace {
                place,
                entry: path.to_owned(),
            });
        };

        let entry = path
            .strip_prefix(folder.trim_end_matches('/'))
            .and_then(|rest| rest.strip_prefix('/'))
            .filter(|rest| !rest.is_empty())
            .ok_or_else(|| PlaceError::OutsideHome {
                path: path.to_owned(),
                folder: folder.to_owned(),
            })?;

        let home_module = self.home_module.get(user).copied().unwrap_or(false);

        let place = PersistPlace {
            owner: if home_module {
                Owner::Home(user.to_owned())
            } else {
                Owner::User(user.to_owned())
            },
            storage: storage.to_owned(),
            kind,
        };

        Ok(NewPlace {
            place,
            entry: entry.to_owned(),
        })
    }
}

#[must_use = "only builds the path"]
fn flake_relative(file: &str) -> String {
    store_relative(file).unwrap_or(file).to_owned()
}

fn option_name(owner: OwnerRef<'_>, storage: &str, kind: PersistKind) -> String {
    let list = match kind {
        PersistKind::Dir => "directories",
        PersistKind::File => "files",
    };

    let storage = render_attr_name(storage);

    match owner {
        OwnerRef::System => format!("environment.persistence.{storage}.{list}"),
        OwnerRef::User(user) => format!(
            "environment.persistence.{storage}.users.{}.{list}",
            render_attr_name(user)
        ),
        OwnerRef::Home(user) => format!(
            "home-manager.users.{}.home.persistence.{storage}.{list}",
            render_attr_name(user)
        ),
    }
}
