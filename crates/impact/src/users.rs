//! The users NixOS declares, from the file its activation reads. The file also holds password hashes,
//! so nothing but the names is taken from it.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::store_file;

/// What names the list of users, and how the list ends.
const LISTS: [(&str, &str); 2] = [
    ("activate", "-users-groups.json"),
    ("etc/systemd/system/userborn.service", "-userborn.json"),
];

#[derive(Deserialize)]
struct Users {
    users: Vec<User>,
}

#[derive(Deserialize)]
struct User {
    name: String,
}

/// Empty when the users of a system are unknown.
pub fn removed(before: &Path, after: &Path) -> Vec<String> {
    let (Some(old), Some(new)) = (users(before), users(after)) else {
        return Vec::new();
    };

    old.difference(&new).cloned().collect()
}

fn users(system: &Path) -> Option<BTreeSet<String>> {
    LISTS.iter().find_map(|(file, end)| {
        let text = fs::read_to_string(system.join(file)).ok()?;
        let list = fs::read_to_string(store_file(&text, end)?).ok()?;

        let users: Users = serde_json::from_str(&list)
            .inspect_err(|error| log::warn!("cannot read the users of a system: {error}"))
            .ok()?;

        Some(users.users.into_iter().map(|user| user.name).collect())
    })
}

#[cfg(test)]
mod tests;
