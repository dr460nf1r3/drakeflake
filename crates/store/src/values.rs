use std::collections::HashMap;
use std::time::Instant;

use drakeflake_render::OptionName;
use serde_json::Value;

use crate::error::ParseError;

#[derive(Debug, Default)]
pub struct ValueSnapshot {
    values: HashMap<OptionName, Value>,
    user_files: HashMap<OptionName, Vec<String>>,
    entries: usize,
}

impl ValueSnapshot {
    pub fn from_json_str(text: &str) -> Result<Self, ParseError> {
        let started = Instant::now();
        let data: Value = serde_json::from_str(text).map_err(ParseError::json("value snapshot"))?;
        let Value::Object(map) = data else {
            return Err(ParseError::NotAnObject("value snapshot"));
        };

        let mut snapshot = Self {
            entries: map.len(),
            ..Self::default()
        };

        for (name, entry) in map {
            let Value::Object(mut fields) = entry else {
                continue;
            };

            let name = OptionName::new(name);
            let value = fields.remove("v");
            let files: Vec<String> = fields
                .remove("u")
                .and_then(|files| match files {
                    Value::Array(items) => Some(items),
                    Value::Null
                    | Value::Bool(_)
                    | Value::Number(_)
                    | Value::String(_)
                    | Value::Object(_) => None,
                })
                .map(|items| {
                    items
                        .into_iter()
                        .filter_map(|item| item.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();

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

    #[must_use = "the lookup has no other effect"]
    pub fn value(&self, name: &OptionName) -> Option<&Value> {
        self.values.get(name)
    }

    #[must_use = "the lookup has no other effect"]
    pub fn user_files(&self, name: &OptionName) -> &[String] {
        self.user_files.get(name).map_or(&[], Vec::as_slice)
    }

    /// Every option set in the user's files, with those files.
    pub fn user_set(&self) -> impl Iterator<Item = (&OptionName, &[String])> {
        self.user_files
            .iter()
            .map(|(name, files)| (name, files.as_slice()))
    }

    #[must_use = "the lookup has no other effect"]
    pub fn is_user_set(&self, name: &OptionName) -> bool {
        self.user_files.contains_key(name)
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
