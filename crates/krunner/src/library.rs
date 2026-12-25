//! The search index of the loaded target, made from what the app and the tray cached.

use core::str::FromStr as _;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::UNIX_EPOCH;

use drakeflake_evaluate::Cache;
use drakeflake_evaluate::cache::{
    FINGERPRINT_FILE, FLEET_FILE, HOME_FILE_PREFIX, HOME_OPTIONS_SUFFIX, HOME_USERS_FILE,
    HOME_VALUES_SUFFIX, HOSTS_FILE, OPTIONS_FILE, PACKAGES_FILE, VALUES_FILE,
};
use drakeflake_exec::Context;
use drakeflake_flake::{Host, SystemKind, Target, find_host, normalize_flake, validate_host};
use drakeflake_fs::fnv1a_hex;
use drakeflake_open::Section;
use drakeflake_render::HostName;
use drakeflake_store::{OptionIndex, PackageIndex, ValueSnapshot};
use drakeflake_validate::{ERROR_KEY, display_value};
use serde::Deserialize;

use crate::hit::Hit;
use crate::index::{SearchIndex, SearchText};

const SEARCH_FILE: &str = "krunner.tsv";

/// Pages about users, Nix and the root file system. `sections.js` marks them with `wholeSystem`.
const SYSTEM_PAGES: [Section; 3] = [Section::Home, Section::Caches, Section::Impermanence];

type Locate = Box<dyn Fn() -> Option<Active> + Send + Sync>;

/// The target that is active in the settings.
pub struct Active {
    pub cache: Cache,
    pub kind: SystemKind,
}

/// The target of the last call. Asking for the name of the machine again can take a second for every letter.
#[derive(Default)]
struct Chosen(Mutex<Option<Choice>>);

struct Choice {
    hosts: Vec<Host>,
    preferred: Option<String>,
    kind: Option<SystemKind>,
    host: Option<Host>,
}

pub struct Library {
    locate: Locate,
    loaded: Mutex<Option<Loaded>>,
}

struct Loaded {
    dir: PathBuf,
    index: Arc<SearchIndex>,
    building: bool,
}

#[derive(Deserialize)]
struct CachedHosts {
    hosts: Vec<Host>,
}

impl Library {
    pub fn new(locate: Locate) -> Self {
        Self {
            locate,
            loaded: Mutex::default(),
        }
    }

    /// The index and the pages of the loaded target, `None` before its first evaluation.
    /// An older index answers while the new one is made, because KRunner does not wait.
    pub fn open(
        self: &Arc<Self>,
    ) -> Option<(Arc<SearchIndex>, impl Iterator<Item = Section> + use<>)> {
        let Active { cache, kind } = (self.locate)()?;
        let hive = cache.contains(FLEET_FILE);
        let index = self.index(cache)?;

        let pages = Section::ALL.into_iter().filter(move |page| {
            (hive || *page != Section::Fleet)
                && (kind != SystemKind::Home || !SYSTEM_PAGES.contains(page))
        });

        Some((index, pages))
    }

    fn index(self: &Arc<Self>, cache: Cache) -> Option<Arc<SearchIndex>> {
        let dir = cache.dir()?.to_owned();
        let mut state = lock(&self.loaded);

        let loaded = match state.take().filter(|loaded| loaded.dir == dir) {
            Some(loaded) => loaded,
            None => Loaded {
                index: Arc::new(stored(&cache).or_else(|| build(&cache))?),
                dir,
                building: false,
            },
        };

        let loaded = state.insert(loaded);
        let index = Arc::clone(&loaded.index);

        // Without a fingerprint an evaluation is writing the files one after the other.
        let outdated =
            !loaded.building && cache.contains(FINGERPRINT_FILE) && index.stamp() != stamp(&cache);

        loaded.building |= outdated;
        drop(state);

        if outdated {
            self.build_later(cache);
        }

        Some(index)
    }

    fn build_later(self: &Arc<Self>, cache: Cache) {
        let library = Arc::clone(self);

        let started = std::thread::Builder::new()
            .name("build-index".to_owned())
            .spawn(move || {
                let index = build(&cache);
                let mut state = lock(&library.loaded);

                if let Some(loaded) = state
                    .as_mut()
                    .filter(|loaded| cache.dir() == Some(loaded.dir.as_path()))
                {
                    loaded.building = false;

                    if let Some(index) = index {
                        loaded.index = Arc::new(index);
                    }
                }
            });

        if let Err(error) = started {
            drakeflake_log::warn!("the search keeps its older index: {error}");
        }
    }
}

impl Chosen {
    fn host(
        &self,
        context: &Context,
        hosts: Vec<Host>,
        preferred: Option<&str>,
        kind: Option<SystemKind>,
    ) -> Option<Host> {
        let mut last = lock(&self.0);

        if let Some(choice) = last.as_ref().filter(|choice| {
            choice.hosts == hosts && choice.preferred.as_deref() == preferred && choice.kind == kind
        }) {
            return choice.host.clone();
        }

        let host = find_host(context, &hosts, preferred, kind).ok();

        *last = Some(Choice {
            hosts,
            preferred: preferred.map(str::to_owned),
            kind,
            host: host.clone(),
        });
        drop(last);
        host
    }
}

/// Finds the active target without evaluating anything.
pub fn locate_active() -> Locate {
    let chosen = Chosen::default();

    Box::new(move || active(&chosen))
}

fn active(chosen: &Chosen) -> Option<Active> {
    let nix = drakeflake_config::load()
        .config
        .targets
        .active()
        .nix
        .clone();

    let flake = normalize_flake(&nix.flake_path);
    let preferred = nix.host.as_ref().map(HostName::as_str);
    let preferred_kind = nix.kind.as_deref().and_then(SystemKind::from_name);

    let cached: Option<CachedHosts> =
        Cache::for_flake(&flake).read_parsed(HOSTS_FILE, |text| serde_json::from_str(text));

    let host = match cached {
        Some(CachedHosts { hosts }) => {
            chosen.host(&Context::system(), hosts, preferred, preferred_kind)?
        }
        None => Host {
            name: preferred.filter(|name| validate_host(name).is_ok())?.into(),
            kind: preferred_kind.unwrap_or_else(SystemKind::native),
        },
    };

    let kind = host.kind;
    let cache = Cache::for_target(&Target {
        flake,
        host: host.name,
        kind,
    });

    Some(Active { cache, kind })
}

fn stored(cache: &Cache) -> Option<SearchIndex> {
    SearchIndex::parse(cache.read(SEARCH_FILE)?)
}

/// Changes whenever a file changes that `build` reads.
fn stamp(cache: &Cache) -> String {
    let Some(dir) = cache.dir() else {
        return String::new();
    };

    let mut files = vec![
        OPTIONS_FILE.to_owned(),
        VALUES_FILE.to_owned(),
        PACKAGES_FILE.to_owned(),
    ];

    for user in cache.read_list(HOME_USERS_FILE) {
        files.extend(home_files(&user));
    }

    let states: Vec<String> = files
        .into_iter()
        .map(|file| {
            let state = fs::metadata(dir.join(&file)).ok().and_then(|found| {
                let changed = found.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
                Some((found.len(), changed))
            });

            format!("{file} {state:?}")
        })
        .collect();

    fnv1a_hex(states.join("\n").as_bytes())
}

fn home_files(user: &str) -> [String; 2] {
    let key = format!("{HOME_FILE_PREFIX}{}", fnv1a_hex(user.as_bytes()));

    [
        format!("{key}{HOME_OPTIONS_SUFFIX}"),
        format!("{key}{HOME_VALUES_SUFFIX}"),
    ]
}

/// `None` when nothing is cached. The stamp is taken first, so a file that changes meanwhile counts as new.
fn build(cache: &Cache) -> Option<SearchIndex> {
    let mut text = SearchText::new(&stamp(cache));

    push_options(&mut text, cache, [OPTIONS_FILE, VALUES_FILE], |name| {
        Some(Hit::Option(name.parse().ok()?))
    });

    for user in cache.read_list(HOME_USERS_FILE) {
        let [options, values] = home_files(&user);

        push_options(&mut text, cache, [&options, &values], |name| {
            format!("home:{user}:{name}").parse().ok()
        });
    }

    let packages = cache.read_parsed(PACKAGES_FILE, PackageIndex::from_str);

    for package in packages.iter().flat_map(PackageIndex::iter) {
        if let Ok(attr) = package.attr.as_str().parse() {
            text.push(&Hit::Package(attr), &package.version, &package.description);
        }
    }

    let written = text.as_str().to_owned();
    let index = text.into_index().filter(|index| !index.is_empty())?;

    // A failed write is logged, and the next start makes the index again.
    cache.write(SEARCH_FILE, &written).ok();
    Some(index)
}

fn push_options(
    text: &mut SearchText,
    cache: &Cache,
    [options, values]: [&str; 2],
    hit: impl Fn(&str) -> Option<Hit>,
) {
    let Some(options) = cache.read_parsed(options, OptionIndex::from_str) else {
        return;
    };

    let values = cache
        .read_parsed(values, ValueSnapshot::from_str)
        .unwrap_or_default();

    for option in options.iter() {
        let Some(hit) = hit(option.name.as_str()) else {
            continue;
        };

        let value = values
            .value(&option.name)
            .filter(|value| value.get(ERROR_KEY).is_none())
            .map(display_value)
            .unwrap_or_default();

        text.push(&hit, &value, &option.summary());
    }
}

pub fn lock<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests;
