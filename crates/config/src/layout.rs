mod error;

use core::fmt;
use core::str::FromStr;
use std::path::Path;

use serde::{Deserialize, Deserializer, Serialize};
use toml::Value;

pub use self::error::{LayoutRuleError, RulesTextError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LayoutMode {
    Single,
    Area,
    #[default]
    AreaModule,
}

impl LayoutMode {
    const ALL: [Self; 3] = [Self::Single, Self::Area, Self::AreaModule];

    #[must_use = "only names the layout"]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Area => "area",
            Self::AreaModule => "area-module",
        }
    }
}

impl fmt::Display for LayoutMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownLayoutMode;

impl FromStr for LayoutMode {
    type Err = UnknownLayoutMode;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|mode| mode.as_str() == name)
            .ok_or(UnknownLayoutMode)
    }
}

impl fmt::Display for UnknownLayoutMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown layout mode")
    }
}

impl core::error::Error for UnknownLayoutMode {}

/// Only built through [`Self::new`] and deserialization, which both check that the file stays inside its folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawRule")]
pub struct LayoutRule {
    prefix: String,
    file: String,
}

#[derive(Deserialize)]
struct RawRule {
    prefix: String,
    file: String,
}

impl TryFrom<RawRule> for LayoutRule {
    type Error = LayoutRuleError;

    fn try_from(raw: RawRule) -> Result<Self, LayoutRuleError> {
        Self::new(&raw.prefix, &raw.file)
    }
}

impl LayoutRule {
    fn new(prefix: &str, file: &str) -> Result<Self, LayoutRuleError> {
        let prefix = prefix.trim();

        if prefix.is_empty() || prefix.split('.').any(str::is_empty) {
            return Err(LayoutRuleError::NotAnOptionPath(prefix.to_owned()));
        }

        Ok(Self {
            prefix: prefix.to_owned(),
            file: clean_file(file)?,
        })
    }

    #[must_use = "only reads the prefix"]
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    #[must_use = "only reads the file"]
    pub fn file(&self) -> &str {
        &self.file
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayoutConfig {
    #[serde(default)]
    pub mode: LayoutMode,
    #[serde(default, deserialize_with = "valid_rules")]
    pub rules: Vec<LayoutRule>,
}

impl LayoutConfig {
    pub fn parse_rules(text: &str) -> Result<Vec<LayoutRule>, RulesTextError> {
        text.lines()
            .enumerate()
            .map(|(number, line)| {
                (
                    number + 1,
                    line.split_once('#').map_or(line, |(code, _)| code).trim(),
                )
            })
            .filter(|(_, line)| !line.is_empty())
            .map(|(number, line)| {
                let (prefix, file) = line
                    .split_once('=')
                    .ok_or(RulesTextError::MissingEquals { line: number })?;

                LayoutRule::new(prefix, file).map_err(|error| RulesTextError::Rule {
                    line: number,
                    error,
                })
            })
            .collect()
    }

    #[must_use = "the rules are only rendered as text"]
    pub fn rules_text(&self) -> String {
        self.rules
            .iter()
            .map(|rule| format!("{} = {}", rule.prefix, rule.file))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

struct SortedRules {
    valid: Vec<LayoutRule>,
    dropped: Vec<String>,
}

#[must_use = "only reads the text"]
pub fn dropped_rules(text: &str) -> Vec<String> {
    #[derive(Deserialize)]
    struct File {
        layout: Option<Layout>,
    }

    #[derive(Deserialize)]
    struct Layout {
        #[serde(default)]
        rules: Vec<Value>,
    }

    toml::from_str::<File>(text)
        .ok()
        .and_then(|file| file.layout)
        .map(|layout| sort_rules(layout.rules).dropped)
        .unwrap_or_default()
}

fn valid_rules<'de, D>(deserializer: D) -> Result<Vec<LayoutRule>, D::Error>
where
    D: Deserializer<'de>,
{
    Vec::<Value>::deserialize(deserializer).map(|rules| sort_rules(rules).valid)
}

fn sort_rules(rules: Vec<Value>) -> SortedRules {
    let mut valid = Vec::new();
    let mut dropped = Vec::new();

    for (index, rule) in rules.into_iter().enumerate() {
        let named = rule
            .get("prefix")
            .and_then(Value::as_str)
            .map_or_else(String::new, |prefix| format!(" (\"{prefix}\")"));

        match rule.try_into::<LayoutRule>() {
            Ok(rule) => valid.push(rule),
            Err(err) => dropped.push(format!(
                "Ignored layout rule {}{named} in config.toml: {}.",
                index + 1,
                err.message().trim_end_matches('.')
            )),
        }
    }

    SortedRules { valid, dropped }
}

fn clean_file(file: &str) -> Result<String, LayoutRuleError> {
    let trimmed = file.trim().trim_start_matches("./");

    if trimmed.is_empty() || trimmed.starts_with('/') {
        return Err(LayoutRuleError::NotRelative(file.trim().to_owned()));
    }

    let valid = trimmed.split('/').all(|part| {
        !part.is_empty()
            && part != "."
            && part != ".."
            && part
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
    });

    if !valid {
        return Err(LayoutRuleError::BadCharacters(trimmed.to_owned()));
    }

    let has_extension = Path::new(trimmed)
        .extension()
        .is_some_and(|ext| ext == "nix");

    Ok(if has_extension {
        trimmed.to_owned()
    } else {
        format!("{trimmed}.nix")
    })
}

#[cfg(test)]
mod tests;
