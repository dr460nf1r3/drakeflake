use std::collections::BTreeMap;

use serde::de::{DeserializeOwned, IgnoredAny};
use serde::{Deserialize, Deserializer};
use serde_json::error::Category;

use crate::error::ParseError;

/// A value of the expected type, or anything else, so one odd field never fails the whole file. A `T` that flattens a `_rest: IgnoredAny` accepts only maps, so an array entry is `Invalid`.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Lenient<T> {
    Valid(T),
    Invalid(IgnoredAny),
}

impl<T> Default for Lenient<T> {
    fn default() -> Self {
        Self::Invalid(IgnoredAny)
    }
}

impl<T> Lenient<T> {
    pub fn valid(self) -> Option<T> {
        match self {
            Self::Valid(value) => Some(value),
            Self::Invalid(IgnoredAny) => None,
        }
    }
}

/// With `#[serde(default)]`, tells a missing field from one set to `null`.
pub fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

pub fn parse_object<T>(
    text: &str,
    what: &'static str,
) -> Result<BTreeMap<String, Lenient<T>>, ParseError>
where
    T: DeserializeOwned,
{
    serde_json::from_str(text).map_err(|source| match source.classify() {
        // Every entry is lenient, so only a document that is not an object fails on its data.
        Category::Data => ParseError::NotAnObject(what),
        Category::Io | Category::Syntax | Category::Eof => ParseError::Json { what, source },
    })
}

/// Refuses exactly what a full parse refuses, without building the index.
pub fn validate_object(text: &str, what: &'static str) -> Result<(), ParseError> {
    parse_object::<IgnoredAny>(text, what).map(drop)
}
