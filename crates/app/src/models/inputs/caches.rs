use std::collections::BTreeMap;
use std::sync::Arc;

use drakeflake_caches::{CacheAddress, CacheInfo, Cachix, CachixName, KNOWN};
use serde_json::{Value, json};

use crate::hub::caches::{Caches, CachesMsg, Holders, Wanted, plain};
use crate::hub::editor::Location;
use crate::hub::{Hub, Request, caches};

#[derive(Default)]
pub struct CacheList {
    caches: Option<Caches>,
    reading: Request,
    tests: BTreeMap<CacheAddress, Test>,
    looking: Request,
    cachix: Option<Cachix>,
    asking: Request,
    holders: Option<Holders>,
}

#[derive(Default)]
struct Test {
    request: Request,
    info: Option<CacheInfo>,
}

#[derive(Default)]
struct Row<'a> {
    host: Option<&'a [Location]>,
    here: bool,
}

impl CacheList {
    pub fn handle(&mut self, message: CachesMsg) {
        match message {
            CachesMsg::Read(reply) => {
                if let Some(caches) = self.reading.answer(reply) {
                    self.caches = Some(caches);
                }
            }
            CachesMsg::Tested(address, reply) => {
                if let Some(test) = self.tests.get_mut(&address) {
                    test.info = test.request.answer(reply);
                }
            }
            CachesMsg::Cachix(reply) => {
                if let Some(cachix) = self.looking.answer(reply) {
                    self.cachix = Some(cachix);
                }
            }
            CachesMsg::Held(reply) => {
                if let Some((caches, holders)) = self.asking.answer(reply) {
                    self.caches = caches.or_else(|| self.caches.take());
                    self.holders = Some(holders);
                }
            }
        }
    }

    pub fn load(&mut self, hub: &Arc<Hub>) {
        if !self.reading.is_running() {
            self.reading.ask((), caches::load(hub));
        }
    }

    pub fn test(&mut self, hub: &Arc<Hub>, address: &str) {
        if let Ok(address) = address.parse::<CacheAddress>() {
            let test = self.tests.entry(address.clone()).or_default();
            test.info = None;
            test.request.ask((), caches::test(hub, address));
        }
    }

    pub fn look_up(&mut self, hub: &Arc<Hub>, name: &str) {
        self.cachix = None;
        self.looking.reset();

        if name.is_empty() {
            return;
        }

        match name.trim().parse::<CachixName>() {
            Ok(name) => self.looking.ask((), caches::look_up(hub, name)),
            Err(error) => self.looking.fail((), &error),
        }
    }

    pub fn ask(&mut self, hub: &Arc<Hub>, wanted: Wanted) {
        self.holders = None;

        let known = self
            .caches
            .as_ref()
            .map(|caches| caches.addresses().map(str::to_owned).collect());

        self.asking.ask((), caches::who_has(hub, wanted, known));
    }

    pub fn stop_asking(&mut self) {
        self.asking.reset();
    }

    pub fn json(&self) -> Value {
        let host_error = self
            .caches
            .as_ref()
            .and_then(|caches| caches.host.as_ref().err());

        json!({
            "loading": self.reading.is_running(),
            "loaded": self.caches.is_some(),
            "enabled": self.enabled(),
            "is_here": self.caches.as_ref().is_some_and(|caches| caches.is_here),
            "error": host_error.map_or_else(|| self.reading.error(), ToString::to_string),
            "local_error": self.caches.as_ref().and_then(|caches| caches.local.as_ref().err()).map(ToString::to_string).unwrap_or_default(),
            "rows": self.rows(),
            "keys": self.keys(),
            "known": KNOWN,
            "looking": self.looking.is_running(),
            "cachix": self.cachix,
            "cachix_error": self.looking.error(),
            "asking": self.asking.is_running(),
            "holders": self.held(),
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
                    "test": address.as_ref().and_then(|address| self.tests.get(address)).map(tested),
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

    /// Null until a question was answered.
    fn held(&self) -> Value {
        if self.asking.failed().is_some() {
            return json!({ "error": self.asking.error() });
        }

        let Some(holders) = &self.holders else {
            return Value::Null;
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

fn tested(Test { request, info }: &Test) -> Value {
    json!({
        "running": request.is_running(),
        "error": request.error(),
        "store_dir": info.as_ref().map(|info| &info.store_dir),
        "priority": info.as_ref().and_then(|info| info.priority),
        "seconds": info.as_ref().map(|info| info.seconds),
    })
}

fn names<'a>(keys: impl Iterator<Item = &'a String>) -> Vec<&'a str> {
    keys.map(String::as_str).collect()
}

#[cfg(test)]
pub mod tests;
