use std::collections::BTreeMap;
use std::sync::Arc;

use drakeflake_caches::{CacheAddress, CacheError, CacheInfo, Cachix, CachixName, KNOWN};
use drakeflake_exec::CancelToken;
use serde_json::{Value, json};

use crate::hub::Hub;
use crate::hub::caches::{Caches, CachesMsg, Holders, Wanted, plain};
use crate::hub::editor::Location;

#[derive(Default)]
pub struct CacheList {
    caches: Option<Caches>,
    loading: bool,
    /// `None` while the cache is asked.
    tests: BTreeMap<CacheAddress, Option<Result<CacheInfo, CacheError>>>,
    looking: bool,
    cachix: Option<Result<Cachix, CacheError>>,
    asking: Option<CancelToken>,
    holders: Option<Result<Holders, CacheError>>,
}

#[derive(Default)]
struct Row<'a> {
    host: Option<&'a [Location]>,
    here: bool,
}

impl CacheList {
    pub fn handle(&mut self, message: CachesMsg) {
        match message {
            CachesMsg::Read(caches) => {
                self.loading = false;
                self.caches = Some(caches);
            }
            CachesMsg::Tested(address, result) => {
                self.tests.insert(address, Some(result));
            }
            CachesMsg::Cachix(result) => {
                self.looking = false;
                self.cachix = Some(result);
            }
            CachesMsg::Held(result) => {
                self.asking = None;
                self.holders = Some(result);
            }
            CachesMsg::Stopped => {
                self.asking.take_if(|token| token.is_cancelled());
            }
        }
    }

    pub fn load(&mut self, hub: &Arc<Hub>) {
        if !self.loading {
            self.loading = true;
            hub.load_caches();
        }
    }

    pub fn test(&mut self, hub: &Arc<Hub>, address: &str) {
        if let Ok(address) = address.parse::<CacheAddress>() {
            self.tests.insert(address.clone(), None);
            hub.test_cache(address);
        }
    }

    pub fn look_up(&mut self, hub: &Arc<Hub>, name: &str) {
        self.cachix = None;

        if name.is_empty() {
            return;
        }

        match name.trim().parse::<CachixName>() {
            Ok(name) => {
                self.looking = true;
                hub.look_up_cachix(name);
            }
            Err(error) => self.cachix = Some(Err(error)),
        }
    }

    pub fn ask(&mut self, hub: &Arc<Hub>, wanted: Wanted) {
        self.stop_asking();
        self.holders = None;

        let known = self
            .caches
            .as_ref()
            .map(|caches| caches.addresses().map(str::to_owned).collect());

        self.asking = Some(hub.who_has(wanted, known));
    }

    pub fn stop_asking(&mut self) {
        if let Some(token) = self.asking.take() {
            token.cancel();
        }
    }

    pub fn json(&self) -> Value {
        let error_of =
            |cachix: &Result<Cachix, CacheError>| cachix.as_ref().err().map(ToString::to_string);

        json!({
            "loading": self.loading,
            "loaded": self.caches.is_some(),
            "enabled": self.enabled(),
            "is_here": self.caches.as_ref().is_some_and(|caches| caches.is_here),
            "error": self.caches.as_ref().and_then(|caches| caches.host.as_ref().err()).map(ToString::to_string).unwrap_or_default(),
            "local_error": self.caches.as_ref().and_then(|caches| caches.local.as_ref().err()).map(ToString::to_string).unwrap_or_default(),
            "rows": self.rows(),
            "keys": self.keys(),
            "known": KNOWN,
            "looking": self.looking,
            "cachix": self.cachix.as_ref().and_then(|cachix| cachix.as_ref().ok()),
            "cachix_error": self.cachix.as_ref().and_then(error_of).unwrap_or_default(),
            "asking": self.asking.is_some(),
            "holders": self.holders.as_ref().map(|holders| self.held(holders)),
        })
    }

    fn enabled(&self) -> bool {
        self.caches
            .as_ref()
            .and_then(|caches| caches.host.as_ref().ok())
            .is_none_or(|host| host.enabled)
    }

    fn rows(&self) -> Vec<Value> {
        let Some(caches) = &self.caches else {
            return Vec::new();
        };

        let of_host = caches.host.iter().flat_map(|host| &host.keys);
        let host_keys = names(of_host.map(|(key, _)| key));
        let local_keys = names(caches.local.iter().flat_map(|local| &local.keys.value));
        let mut rows: BTreeMap<&str, Row<'_>> = BTreeMap::new();

        for (address, places) in caches.host.iter().flat_map(|host| &host.substituters) {
            rows.entry(plain(address)).or_default().host = Some(places);
        }

        for address in caches
            .local
            .iter()
            .flat_map(|local| &local.substituters.value)
        {
            rows.entry(plain(address)).or_default().here = true;
        }

        rows.into_iter()
            .map(|(text, row)| {
                let address = text.parse::<CacheAddress>().ok();

                let lacks = |keys: &[&str]| {
                    address
                        .as_ref()
                        .is_some_and(|address| !keys.iter().any(|key| address.matches_key(key)))
                };

                json!({
                    "address": text,
                    "host": row.host.is_some(),
                    "here": row.here,
                    "places": row.host.unwrap_or_default(),
                    "host_lacks_key": row.host.is_some() && lacks(&host_keys),
                    "here_lacks_key": row.here && lacks(&local_keys),
                    "testable": address.is_some(),
                    "test": address.as_ref().and_then(|address| self.tests.get(address)).map(|test| tested(test.as_ref())),
                })
            })
            .collect()
    }

    fn keys(&self) -> Vec<Value> {
        let Some(caches) = &self.caches else {
            return Vec::new();
        };

        let host = caches.host.iter().flat_map(|host| &host.keys);
        let local = caches.local.iter().flat_map(|local| &local.keys.value);
        let mut keys: BTreeMap<&str, (bool, bool)> = BTreeMap::new();

        for (key, _) in host {
            keys.entry(key).or_default().0 = true;
        }

        for key in local {
            keys.entry(key).or_default().1 = true;
        }

        keys.into_iter()
            .map(|(key, (in_host, here))| json!({ "key": key, "host": in_host, "here": here }))
            .collect()
    }

    fn held(&self, holders: &Result<Holders, CacheError>) -> Value {
        let holders = match holders {
            Ok(holders) => holders,
            Err(error) => return json!({ "error": error.to_string() }),
        };

        let configured: Vec<&str> = self
            .caches
            .iter()
            .flat_map(Caches::addresses)
            .map(plain)
            .collect();

        let found: BTreeMap<&String, Vec<Value>> = holders
            .found
            .iter()
            .map(|(package, caches)| {
                let caches = caches.iter().map(|cache| {
                    let known = KNOWN.iter().find(|known| known.address == cache.as_str());

                    json!({
                        "address": cache,
                        "name": known.map_or_else(|| cache.as_str().trim_start_matches("https://"), |known| known.name),
                        "configured": configured.contains(&cache.as_str()),
                        "key": known.map(|known| known.key).unwrap_or_default(),
                    })
                });

                (package, caches.collect())
            })
            .collect();

        json!({
            "error": "",
            "found": found,
            "asked": holders.asked,
            "silent": holders.silent,
            "unasked": holders.unasked,
            "packages": holders.packages,
            "left_out": holders.left_out,
        })
    }
}

fn tested(test: Option<&Result<CacheInfo, CacheError>>) -> Value {
    match test {
        None => json!({ "running": true, "error": "" }),
        Some(Err(error)) => json!({ "running": false, "error": error.to_string() }),
        Some(Ok(info)) => json!({
            "running": false,
            "error": "",
            "store_dir": info.store_dir,
            "priority": info.priority,
            "seconds": info.seconds,
        }),
    }
}

fn names<'a>(keys: impl Iterator<Item = &'a String>) -> Vec<&'a str> {
    keys.map(String::as_str).collect()
}

#[cfg(test)]
mod tests;
