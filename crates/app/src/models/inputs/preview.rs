use drakeflake_closure::{StoreName, Upcoming};
use serde_json::{Value, json};

use crate::hub::{PreviewError, UpdatePreview};

pub fn json_of(preview: &Result<UpdatePreview, PreviewError>) -> Value {
    let found = match preview {
        Ok(found) => found,
        Err(error) => {
            return json!({
                "error": error.to_string(),
                "config_fails": config_fails(error),
                "moved": [],
                "changes": null,
                "built": [],
            });
        }
    };

    let moved: Vec<Value> = found
        .moved
        .iter()
        .map(|moved| json!({ "input": moved.input, "from": moved.from, "to": moved.to }))
        .collect();

    let changes = found.changes.as_ref().map(|changes| {
        changes
            .iter()
            .map(|change| {
                json!({
                    "name": change.name,
                    "old": change.old,
                    "new": change.new,
                    "built": change.built,
                })
            })
            .collect::<Vec<_>>()
    });

    let Upcoming {
        built,
        derivations: _,
        fetched,
        download,
        unpacked,
    } = &found.upcoming;

    let packages: Vec<Value> = built
        .iter()
        .filter(|name| is_package(name))
        .map(|name| {
            json!({
                "name": name.label(),
                "seconds": found.last_builds.took(name).map(|took| took.as_secs()),
            })
        })
        .collect();

    json!({
        "error": "",
        "moved": moved,
        "changes": changes,
        "generated": built.len() - packages.len(),
        "built": packages,
        "fetched": fetched.len(),
        "download": download,
        "unpacked": unpacked,
    })
}

/// The derivations of the packages in `built` of the JSON.
pub fn derivations(upcoming: &Upcoming) -> Vec<String> {
    upcoming
        .built
        .iter()
        .zip(&upcoming.derivations)
        .filter(|(name, _)| is_package(name))
        .map(|(_, derivation)| derivation.clone())
        .collect()
}

/// Whether the configuration does not evaluate, which the Upgrade Assistant can help with.
const fn config_fails(error: &PreviewError) -> bool {
    match error {
        PreviewError::Flake(error) => !error.is_cancelled() && !error.is_timeout(),
        PreviewError::NotLocal
        | PreviewError::Cancelled
        | PreviewError::Folder(_)
        | PreviewError::Lock(_)
        | PreviewError::Relock(_) => false,
    }
}

/// The system, its initrd and folders such as `dbus-1` look like packages with a version.
fn is_package(name: &StoreName) -> bool {
    let is_generated = ["nixos-system-", "darwin-system-", "initrd-"]
        .iter()
        .any(|prefix| name.name.starts_with(prefix));

    name.is_versioned() && name.version != "1" && !is_generated
}
