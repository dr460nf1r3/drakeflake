//! Secrets the generated file declares, saved or only staged.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

use drakeflake_flake::DeclaredSecret;
use drakeflake_state::ManagedState;
use drakeflake_validate::relative_path;

use super::names::SecretName;
use crate::hub::{Declared, PlacedSecret, SecretFile};

#[derive(Debug, Default)]
pub struct Planned {
    /// All with an option in the generated file.
    pub names: BTreeSet<SecretName>,
    /// Those the evaluated system does not have yet.
    pub new: Vec<PlacedSecret>,
}

impl Planned {
    /// `folder` is the one of the generated file below the flake.
    pub fn of(
        plan: &ManagedState,
        files: &[SecretFile],
        declared: Option<&Declared>,
        folder: Option<&Path>,
    ) -> Self {
        let mut secrets: BTreeMap<SecretName, BTreeMap<String, &str>> = BTreeMap::new();

        for (option, value) in &plan.options {
            if let Some((secret, leaf)) = SecretName::of(option) {
                secrets
                    .entry(secret)
                    .or_default()
                    .insert(leaf, value.input.as_str());
            }
        }

        let new = secrets
            .iter()
            .filter(|(secret, _)| {
                !declared.is_some_and(|declared| declares(&declared.secrets, secret))
            })
            .map(|(secret, set)| placed(secret, set, files, declared, folder))
            .collect();

        Self {
            names: secrets.into_keys().collect(),
            new,
        }
    }
}

pub fn declares(secrets: &[PlacedSecret], name: &SecretName) -> bool {
    secrets.iter().any(|placed| is_named(placed, name))
}

pub fn is_named(placed: &PlacedSecret, name: &SecretName) -> bool {
    placed.secret.user == name.user && placed.secret.name == name.name
}

fn placed(
    name: &SecretName,
    set: &BTreeMap<String, &str>,
    files: &[SecretFile],
    declared: Option<&Declared>,
    folder: Option<&Path>,
) -> PlacedSecret {
    let of_scope = declared.and_then(|declared| {
        declared
            .scopes
            .iter()
            .find(|place| place.scope.user == name.user)
    });

    let default = |leaf: &str, other: &str| {
        set.get(leaf)
            .map_or_else(|| other.to_owned(), |text| (*text).to_owned())
    };

    let file = set.get("sopsFile").map_or_else(
        || of_scope?.file.clone(),
        |typed| {
            files
                .iter()
                .find(|file| sops_file(folder, &file.name).as_deref() == Some(*typed))
                .map(|file| file.path.clone())
        },
    );

    PlacedSecret {
        secret: DeclaredSecret {
            user: name.user.clone(),
            name: name.name.clone(),
            key: default(
                "key",
                of_scope
                    .and_then(|place| place.scope.key.as_deref())
                    .unwrap_or(&name.name),
            ),
            format: default(
                "format",
                of_scope.map_or("yaml", |place| place.scope.format.as_str()),
            ),
            path: default("path", ""),
            file: String::new(),
            owner: default("owner", ""),
            group: default("group", ""),
            mode: default("mode", "0400"),
        },
        file,
    }
}

/// `name` below the flake as a path literal from `folder`. `None` when no literal can hold it.
pub fn sops_file(folder: Option<&Path>, name: &str) -> Option<String> {
    let up = folder?
        .components()
        .filter(|part| matches!(part, Component::Normal(_)))
        .count();

    let start = if up == 0 {
        "./".to_owned()
    } else {
        "../".repeat(up)
    };

    let path = format!("{start}{name}");
    (relative_path(&path) == Some(&path)).then_some(path)
}
