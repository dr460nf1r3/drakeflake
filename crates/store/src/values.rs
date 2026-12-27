use core::str::FromStr;
use std::collections::{HashMap, HashSet};
use std::time::Instant;

use drakeflake_render::OptionName;
use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::Value;

use crate::error::ParseError;
use crate::raw::{Lenient, parse_object, present};

#[derive(Deserialize)]
struct RawEntry {
    #[serde(default, rename = "v", deserialize_with = "present")]
    value: Option<Value>,
    #[serde(default, rename = "u")]
    files: Lenient<Vec<Lenient<String>>>,
    #[serde(default, rename = "m")]
    by_module: bool,
    #[serde(flatten)]
    _rest: IgnoredAny,
}

#[derive(Debug, Default)]
pub struct ValueSnapshot {
    values: HashMap<OptionName, Value>,
    user_files: HashMap<OptionName, Vec<String>>,
    by_module: HashSet<OptionName>,
    entries: usize,
}

impl FromStr for ValueSnapshot {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let started = Instant::now();
        let map = parse_object::<RawEntry>(text, "value snapshot")?;

        let mut snapshot = Self {
            entries: map.len(),
            ..Self::default()
        };

        for (name, entry) in map {
            let Some(RawEntry {
                value,
                files,
                by_module,
                _rest: _,
            }) = entry.valid()
            else {
                continue;
            };

            let name = OptionName::new(name);
            let files: Vec<String> = files
                .valid()
                .unwrap_or_default()
                .into_iter()
                .filter_map(Lenient::valid)
                .collect();

            if by_module {
                snapshot.by_module.insert(name.clone());
            }

            if !files.is_empty() {
                snapshot.user_files.insert(name.clone(), files);
            }

            if let Some(value) = value {
                snapshot.values.insert(name, value);
            }
        }

        log::debug!(
            "value snapshot: {} options, {} values, {} user-set, from {} bytes in {:?}",
            snapshot.entries,
            snapshot.values.len(),
            snapshot.user_files.len(),
            text.len(),
            started.elapsed()
        );
        Ok(snapshot)
    }
}

impl ValueSnapshot {
    #[must_use = "the lookup has no other effect"]
    pub fn value(&self, name: &OptionName) -> Option<&Value> {
        self.values.get(name)
    }

    #[must_use = "the lookup has no other effect"]
    pub fn user_files(&self, name: &OptionName) -> &[String] {
        self.user_files.get(name).map_or(&[], Vec::as_slice)
    }

    pub fn user_set(&self) -> impl Iterator<Item = (&OptionName, &[String])> {
        self.user_files
            .iter()
            .map(|(name, files)| (name, files.as_slice()))
    }

    #[must_use = "the lookup has no other effect"]
    pub fn is_user_set(&self, name: &OptionName) -> bool {
        self.user_files.contains_key(name)
    }

    /// Set by a module of NixOS or of an input. Its value was not evaluated.
    #[must_use = "the lookup has no other effect"]
    pub fn is_module_set(&self, name: &OptionName) -> bool {
        self.by_module.contains(name)
    }

    #[must_use = "counting has no other effect"]
    pub fn len(&self) -> usize {
        self.values.len()
    }

    #[must_use = "checking emptiness has no other effect"]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    #[must_use = "counting has no other effect"]
    pub const fn option_count(&self) -> usize {
        self.entries
    }
}
