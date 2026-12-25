use core::fmt;

use drakeflake_flake::OptionSource;
use drakeflake_render::OptionName;
use drakeflake_store::{ParseError, ValueSnapshot};
use serde_json::{Map, Value};

use super::{Cache, VALUES_FILE, tree_file};

/// Why some values could not be updated without evaluating all of them.
#[derive(Debug)]
pub struct MergeError(Cause);

#[derive(Debug)]
enum Cause {
    NotCached(String),
    NotAnObject {
        what: &'static str,
        source: serde_json::Error,
    },
    Snapshot(ParseError),
    Write {
        name: String,
        source: std::io::Error,
    },
}

impl fmt::Display for MergeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Cause::NotCached(name) => write!(f, "{name} is not cached"),
            Cause::NotAnObject { what, source } => {
                write!(f, "the {what} values are not a JSON object: {source}")
            }
            Cause::Snapshot(error) => write!(f, "{error:#}"),
            Cause::Write { name, source } => write!(f, "cannot cache {name}: {source}"),
        }
    }
}

impl core::error::Error for MergeError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match &self.0 {
            Cause::NotCached(_) => None,
            Cause::NotAnObject { what: _, source } => Some(source),
            Cause::Snapshot(error) => Some(error),
            Cause::Write { name: _, source } => Some(source),
        }
    }
}

impl From<Cause> for MergeError {
    fn from(cause: Cause) -> Self {
        Self(cause)
    }
}

impl Cache {
    /// Puts `fresh` in place of the cached values of `requested`. One that `fresh` lacks is gone.
    pub fn merge_values(
        &self,
        tree: &OptionSource,
        fresh: &str,
        requested: &[OptionName],
    ) -> Result<ValueSnapshot, MergeError> {
        let name = tree_file(tree, VALUES_FILE);
        let cached = self
            .read(&name)
            .ok_or_else(|| Cause::NotCached(name.clone()))?;

        let merged = merged(&cached, fresh, requested)?;
        let snapshot = merged.parse::<ValueSnapshot>().map_err(Cause::Snapshot)?;

        self.write(&name, &merged)
            .map_err(|source| Cause::Write { name, source })?;
        Ok(snapshot)
    }
}

fn merged(cached: &str, fresh: &str, requested: &[OptionName]) -> Result<String, Cause> {
    let parse = |text: &str, what: &'static str| {
        serde_json::from_str::<Map<String, Value>>(text)
            .map_err(|source| Cause::NotAnObject { what, source })
    };

    let mut merged = parse(cached, "cached")?;
    let fresh = parse(fresh, "updated")?;

    for name in requested {
        merged.remove(name.as_str());
    }

    merged.extend(fresh);

    Ok(Value::Object(merged).to_string())
}

#[cfg(test)]
mod tests;
