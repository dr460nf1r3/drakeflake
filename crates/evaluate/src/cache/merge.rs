use drakeflake_flake::OptionSource;
use drakeflake_render::OptionName;
use drakeflake_store::{ParseError, ValueSnapshot};
use serde_json::{Map, Value};
use thiserror::Error;

use super::{Cache, VALUES_FILE, tree_file};

/// Why some values could not be updated without evaluating all of them.
#[derive(Debug, Error)]
#[error(transparent)]
pub struct MergeError(#[from] Cause);

#[derive(Debug, Error)]
enum Cause {
    #[error("{0} is not cached")]
    NotCached(String),
    #[error("the {what} values are not a JSON object: {source}")]
    NotAnObject {
        what: &'static str,
        source: serde_json::Error,
    },
    #[error("{0:#}")]
    Snapshot(#[source] ParseError),
    #[error("cannot cache {name}: {source}")]
    Write {
        name: String,
        source: std::io::Error,
    },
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
