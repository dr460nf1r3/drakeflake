use std::path::{Path, PathBuf};

use drakeflake_devshell::Template;
use drakeflake_flake::shell_installable;
use serde::Deserialize;
use serde_json::{Value, json};

use super::Stage;
use crate::hub::devshells::{NewShell, Shell};

/// The choices of the sheet.
#[derive(Deserialize)]
struct Choice {
    template: String,
    packages: Vec<String>,
    repository: bool,
    allow: bool,
}

pub fn new_shell(dir: PathBuf, choice: &Value) -> Option<NewShell> {
    let choice = Choice::deserialize(choice)
        .inspect_err(|error| log::error!("the new shell is not understood: {error}"))
        .ok()?;

    Some(NewShell {
        dir,
        template: Template::from_name(&choice.template)?,
        packages: choice.packages.into_iter().map(Into::into).collect(),
        repository: choice.repository,
        allow: choice.allow,
    })
}

/// The loaded flake comes first, and only once.
pub fn folder_rows(loaded: Option<&Path>, remembered: &[String]) -> Value {
    let loaded = loaded.map(|dir| dir.to_string_lossy().into_owned());

    let others = remembered
        .iter()
        .filter(|folder| loaded.as_ref() != Some(*folder))
        .map(|folder| json!({"path": folder, "loaded": false}));

    loaded
        .iter()
        .map(|folder| json!({"path": folder, "loaded": true}))
        .chain(others)
        .collect()
}

pub fn templates() -> Value {
    Template::ALL
        .into_iter()
        .map(|template| {
            json!({
                "name": template.as_str(),
                "packages": template.packages(&[]).unwrap_or_default(),
            })
        })
        .collect()
}

pub fn shell_row(shell: &Shell) -> Value {
    let facts = shell.facts.as_ref();

    json!({
        "name": shell.name,
        "error": facts.err(),
        "packages": facts.map_or(&[][..], |facts| &facts.packages),
        "hook": facts.is_ok_and(|facts| facts.hook),
        "openable": shell_installable(&shell.name).is_some(),
        "listed": shell.listed.as_deref().unwrap_or_default(),
        "refusal": shell.listed.as_ref().err(),
    })
}

pub fn outcome(stage: &Stage, direnv_error: &str) -> Value {
    let (name, detail) = match stage {
        Stage::Idle => ("", ""),
        Stage::Writing => ("writing", ""),
        Stage::Checking => ("checking", ""),
        Stage::Ready => ("ready", ""),
        Stage::Broken(error) => ("broken", error.as_str()),
        Stage::NotWritten => ("not-written", ""),
        Stage::Undone => ("undone", ""),
    };

    json!({"state": name, "detail": detail, "direnv": direnv_error})
}
