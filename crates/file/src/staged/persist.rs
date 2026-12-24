use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use serde::de::value::StrDeserializer;
use serde::de::{DeserializeOwned, IntoDeserializer as _};
use serde_json::{Value, json};

use super::StagedChanges;

impl From<&Value> for StagedChanges {
    fn from(saved: &Value) -> Self {
        Self {
            options: parse_field(saved, "options"),
            packages: parse_field(saved, "packages"),
            modules: parse_field(saved, "modules"),
            sources: parse_field(saved, "sources"),
        }
    }
}

impl StagedChanges {
    #[must_use = "only builds the text"]
    pub fn to_json(&self) -> String {
        json!({
            "options": self.options,
            "packages": self.packages,
            "modules": self.modules,
            "sources": self.sources,
        })
        .to_string()
    }

    pub fn load(path: &Path) -> io::Result<Option<Self>> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };

        let saved = serde_json::from_str::<Value>(&text)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;

        Ok(Some(Self::from(&saved)))
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if self.is_empty() {
            return match std::fs::remove_file(path) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                Ok(()) | Err(_) => Ok(()),
            };
        }

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        drakeflake_fs::atomic_write(path, &self.to_json())
    }
}

fn parse_field<MapKey, Change>(saved: &Value, field: &str) -> BTreeMap<MapKey, Change>
where
    MapKey: Ord + DeserializeOwned,
    Change: DeserializeOwned,
{
    let Some(value) = saved.get(field) else {
        return BTreeMap::new();
    };

    let Some(map) = value.as_object() else {
        log::warn!("ignoring invalid staged {field}: not an object");
        return BTreeMap::new();
    };

    let mut kept = BTreeMap::new();
    for (raw_key, raw_value) in map {
        let raw: StrDeserializer<'_, serde::de::value::Error> =
            raw_key.as_str().into_deserializer();

        let key: MapKey = match MapKey::deserialize(raw) {
            Ok(key) => key,
            Err(error) => {
                log::warn!("ignoring invalid staged {field} key: {error}");
                continue;
            }
        };

        match Change::deserialize(raw_value) {
            Ok(staged) => {
                kept.insert(key, staged);
            }
            Err(error) => {
                log::warn!("ignoring invalid staged {field} entry: {error}");
            }
        }
    }

    kept
}
