use drakeflake_caches::{CacheAddress, CacheKey};
use drakeflake_file::{LIST_TYPE, list_input, listed};

use super::ChangeModel;
use crate::hub::caches::{KEYS, SUBSTITUTERS};

impl ChangeModel {
    /// A cache without its key, or a key without its cache, does nothing, so both are staged or none.
    pub(super) fn add_cache(&mut self, address: &str, keys: &str) -> Result<(), String> {
        let address: CacheAddress = address.parse().map_err(text)?;
        let keys: Vec<CacheKey> = keys
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<_, _>>()
            .map_err(text)?;

        if keys.is_empty() {
            return Err("The cache needs its public key.".to_owned());
        }

        let caches = self.with(SUBSTITUTERS, &[address.as_str()])?;
        let keys: Vec<&str> = keys.iter().map(CacheKey::as_str).collect();
        let keys = self.with(KEYS, &keys)?;

        for (option, entries) in [(SUBSTITUTERS, caches), (KEYS, keys)] {
            let error = self.stage_setting(
                option.to_owned(),
                LIST_TYPE.to_owned(),
                list_input(&entries),
                self.staged_settings(option.to_owned()),
            );

            if !error.is_empty() {
                return Err(error);
            }
        }

        Ok(())
    }

    fn with(&self, option: &str, added: &[&str]) -> Result<Vec<String>, String> {
        let mut entries = listed(&self.plan(), option).ok_or_else(|| {
            format!(
                "{option} is set for one host or as an expression. Add the cache on the Options page."
            )
        })?;

        for entry in added {
            if !entries.iter().any(|known| known == entry) {
                entries.push((*entry).to_owned());
            }
        }

        Ok(entries)
    }
}

fn text(error: impl ToString) -> String {
    error.to_string()
}
