use std::path::Path;

use saphyr::{LoadableYamlNode as _, Yaml};
use serde::Serialize;
use serde_json::{Map, Value};

const METADATA: &str = "sops";
const MARK: &str = "ENC[AES256_GCM,";

/// The fields that name who can decrypt: age, PGP, AWS, Google, Azure, and Vault.
const RECIPIENTS: [&str; 6] = [
    "recipient",
    "fp",
    "arn",
    "resource_id",
    "vault_url",
    "vault_address",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Yaml,
    Json,
    Dotenv,
    Ini,
    Binary,
}

impl Format {
    /// As sops-nix names it.
    #[must_use = "only names the format"]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Yaml => "yaml",
            Self::Json => "json",
            Self::Dotenv => "dotenv",
            Self::Ini => "ini",
            Self::Binary => "binary",
        }
    }

    /// sops-nix takes a single key only from these.
    #[must_use = "only looks at the format"]
    pub const fn has_keys(self) -> bool {
        matches!(self, Self::Yaml | Self::Json)
    }

    /// As sops picks it.
    fn of(path: &Path) -> Self {
        match path.extension().and_then(|extension| extension.to_str()) {
            Some("yaml" | "yml") => Self::Yaml,
            Some("json") => Self::Json,
            Some("env") => Self::Dotenv,
            Some("ini") => Self::Ini,
            _ => Self::Binary,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Encrypted {
    pub format: Format,
    /// Names with `/` between the levels, as sops-nix takes them from YAML and JSON. Empty for a
    /// binary file.
    pub keys: Vec<String>,
    pub recipients: Vec<String>,
    pub modified: String,
}

impl Encrypted {
    /// `None` for anything that is not encrypted with sops.
    #[must_use = "the text is only read"]
    pub fn parse(path: &Path, text: &str) -> Option<Self> {
        if !text.contains(MARK) {
            return None;
        }

        let format = Format::of(path);

        let mut tree = match format {
            Format::Yaml => yaml(text)?,
            Format::Json | Format::Binary => serde_json::from_str(text).ok()?,
            Format::Dotenv => dotenv(text),
            Format::Ini => ini(text),
        };

        let metadata = tree.as_object_mut()?.remove(METADATA)?;
        let mut keys = Vec::new();
        let mut recipients = Vec::new();

        if format != Format::Binary {
            leaves(&tree, "", &mut keys);
        }

        holders(&metadata, &mut recipients);

        Some(Self {
            format,
            keys,
            recipients,
            modified: metadata.get("lastmodified")?.as_str()?.to_owned(),
        })
    }
}

fn yaml(text: &str) -> Option<Value> {
    Yaml::load_from_str(text).ok()?.first().map(json_of)
}

/// Only names and strings matter here, so every other scalar reads as null.
fn json_of(node: &Yaml<'_>) -> Value {
    if let Some(mapping) = node.as_mapping() {
        return mapping
            .iter()
            .filter_map(|(key, value)| Some((key.as_str()?.to_owned(), json_of(value))))
            .collect::<Map<_, _>>()
            .into();
    }

    if let Some(items) = node.as_sequence() {
        return items.iter().map(json_of).collect();
    }

    node.as_str().map_or(Value::Null, Value::from)
}

fn dotenv(text: &str) -> Value {
    let mut keys = Map::new();
    let mut metadata = Map::new();

    let fields = text
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('='));

    for (name, value) in fields {
        if let Some(field) = name.strip_prefix("sops_") {
            metadata.insert(field.to_owned(), value.into());
        } else {
            keys.insert(name.to_owned(), value.into());
        }
    }

    keys.insert(METADATA.to_owned(), metadata.into());
    keys.into()
}

fn ini(text: &str) -> Value {
    let mut sections = Map::new();
    let mut section = "DEFAULT".to_owned();

    for line in text.lines().map(str::trim) {
        if let Some(name) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            name.clone_into(&mut section);
            continue;
        }

        if !line.starts_with([';', '#'])
            && let Some((name, value)) = line.split_once('=')
            && let Some(fields) = sections
                .entry(section.clone())
                .or_insert_with(|| Map::new().into())
                .as_object_mut()
        {
            fields.insert(name.trim().to_owned(), value.trim().into());
        }
    }

    sections.into()
}

fn leaves(node: &Value, path: &str, found: &mut Vec<String>) {
    match node {
        Value::Object(fields) => {
            for (name, value) in fields {
                let inner = if path.is_empty() {
                    name.clone()
                } else {
                    format!("{path}/{name}")
                };

                leaves(value, &inner, found);
            }
        }
        // sops-nix cannot address the entries of a list.
        Value::Array(_) => {}
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {
            found.push(path.to_owned());
        }
    }
}

/// Flat formats write the path of a field into its name, as in `age__list_0__map_recipient`.
fn holders(node: &Value, found: &mut Vec<String>) {
    match node {
        Value::Object(fields) => {
            for (name, value) in fields {
                let field = name
                    .rsplit_once("__map_")
                    .map_or(name.as_str(), |(_, last)| last);

                match value.as_str() {
                    Some(holder) if RECIPIENTS.contains(&field) => found.push(holder.to_owned()),
                    _ => holders(value, found),
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                holders(item, found);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

#[cfg(test)]
mod tests;
