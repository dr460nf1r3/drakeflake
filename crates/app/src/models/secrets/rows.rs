use std::path::Path;

use drakeflake_flake::DeclaredSecret;
use drakeflake_sops::Format;
use serde_json::{Value, json};

use super::names::SecretName;
use super::planned::{Planned, is_named};
use crate::hub::{PlacedSecret, SecretFile};

/// `declared` is `None` until the system is evaluated.
pub fn search(
    files: &[SecretFile],
    declared: Option<&[PlacedSecret]>,
    planned: &Planned,
    query: &str,
) -> Value {
    let rows: Vec<Value> = files
        .iter()
        .map(|file| (file, secrets_of(&file.path, declared, planned)))
        .filter(|(file, secrets)| matches(file, secrets, query))
        .map(|(file, secrets)| row(file, &secrets, declared.is_some(), planned))
        .collect();

    let elsewhere: Vec<Value> = declared
        .unwrap_or_default()
        .iter()
        .filter(|placed| {
            !files
                .iter()
                .any(|file| Some(&file.path) == placed.file.as_ref())
        })
        .map(|placed| {
            json!({
                "name": placed.secret.name,
                "user": placed.secret.user,
                // A local file without encryption lies readable in the store.
                "plain": placed.file.is_some(),
            })
        })
        .collect();

    json!({ "rows": rows, "elsewhere": elsewhere })
}

fn secrets_of<'a>(
    file: &Path,
    declared: Option<&'a [PlacedSecret]>,
    planned: &'a Planned,
) -> Vec<&'a PlacedSecret> {
    declared
        .unwrap_or_default()
        .iter()
        .chain(&planned.new)
        .filter(|placed| placed.file.as_deref() == Some(file))
        .collect()
}

fn matches(file: &SecretFile, secrets: &[&PlacedSecret], query: &str) -> bool {
    let has = |text: &str| text.to_lowercase().contains(query);

    has(&file.name)
        || file.encrypted.keys.iter().any(|key| has(key))
        || secrets.iter().any(|placed| has(&placed.secret.name))
}

fn row(file: &SecretFile, secrets: &[&PlacedSecret], is_known: bool, planned: &Planned) -> Value {
    let keys = &file.encrypted.keys;

    let shown: Vec<Value> = secrets
        .iter()
        .map(|placed| {
            let secret = &placed.secret;
            let name = SecretName::new(secret.user.as_deref(), &secret.name);

            json!({
                "name": secret.name,
                "user": secret.user,
                "staged": planned.new.iter().any(|new| is_named(new, &name)),
                "managed": planned.names.contains(&name),
                "key": secret.key,
                "path": secret.path,
                "access": access(secret),
                "missing": is_missing(file, placed),
            })
        })
        .collect();

    let takes_whole = secrets.iter().any(|placed| takes_file(file, placed));

    let unused: Vec<&String> = keys
        .iter()
        .filter(|_| is_known && !takes_whole)
        .filter(|key| !secrets.iter().any(|placed| placed.secret.key == **key))
        .collect();

    json!({
        "file": file.path.to_string_lossy(),
        "name": file.name,
        "format": file.encrypted.format,
        "keys": keys,
        "has_keys": file.encrypted.format.has_keys(),
        "recipients": file.encrypted.recipients,
        "modified": file.encrypted.modified,
        "untracked": file.untracked,
        "secrets": shown,
        "unused": unused,
        "whole_unused": is_known && secrets.is_empty() && !file.encrypted.format.has_keys(),
        "missing": secrets.iter().filter(|placed| is_missing(file, placed)).count(),
    })
}

fn access(secret: &DeclaredSecret) -> String {
    let mode = &secret.mode;
    let owner = match secret.owner.as_str() {
        "" if secret.user.is_none() => "root",
        owner => owner,
    };

    match (owner, secret.group.as_str()) {
        ("", "") => mode.clone(),
        ("", name) | (name, "") => format!("{name} {mode}"),
        (owner, group) => format!("{owner}:{group} {mode}"),
    }
}

fn takes_file(file: &SecretFile, placed: &PlacedSecret) -> bool {
    let secret = &placed.secret;

    // sops-nix writes these formats as they are and ignores the key.
    matches!(secret.format.as_str(), "binary" | "dotenv" | "ini")
        || file.encrypted.format == Format::Binary
        || secret.key.is_empty()
}

fn is_missing(file: &SecretFile, placed: &PlacedSecret) -> bool {
    !takes_file(file, placed) && !file.encrypted.keys.contains(&placed.secret.key)
}
