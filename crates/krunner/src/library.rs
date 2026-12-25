//! The search index of the loaded target, made from what the app and the tray cached.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use drakeflake_evaluate::Cache;
use drakeflake_exec::Context;
use drakeflake_flake::{
    Host, OptionSource, SystemKind, Target, find_host, normalize_flake, validate_host,
};
use drakeflake_open::Section;
use drakeflake_render::HostName;
use drakeflake_store::PackageIndex;
use drakeflake_validate::{ERROR_KEY, display_value};

use crate::hit::Hit;
use crate::index::{SearchIndex, SearchText};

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
    cache: Cache,
    index: Arc<SearchIndex>,
    building: bool,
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
        let hive = drakeflake_evaluate::is_hive(&cache);
        let index = self.index(cache, kind)?;

        let pages = Section::ALL.into_iter().filter(move |page| {
            (hive || *page != Section::Fleet)
                && (kind != SystemKind::Home || !SYSTEM_PAGES.contains(page))
        });

        Some((index, pages))
    }

    fn index(self: &Arc<Self>, cache: Cache, kind: SystemKind) -> Option<Arc<SearchIndex>> {
        let mut state = lock(&self.loaded);

        let loaded = match state.take().filter(|loaded| loaded.cache == cache) {
            Some(loaded) => loaded,
            None => Loaded {
                index: Arc::new(stored(&cache).or_else(|| build(&cache, kind))?),
                cache: cache.clone(),
                building: false,
            },
        };

        let loaded = state.insert(loaded);
        let index = Arc::clone(&loaded.index);

        let outdated = !loaded.building && cache.changed_since(index.stamp());

        loaded.building |= outdated;
        drop(state);

        if outdated {
            self.build_later(cache, kind);
        }

        Some(index)
    }

    fn build_later(self: &Arc<Self>, cache: Cache, kind: SystemKind) {
        let library = Arc::clone(self);

        let started = std::thread::Builder::new()
            .name("build-index".to_owned())
            .spawn(move || {
                let index = build(&cache, kind);
                let mut state = lock(&library.loaded);

                if let Some(loaded) = state.as_mut().filter(|loaded| loaded.cache == cache) {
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

    let host = match Cache::for_flake(&flake).last_hosts() {
        Some(hosts) => chosen.host(&Context::system(), hosts, preferred, preferred_kind)?,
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
    SearchIndex::parse(cache.search_index()?)
}

/// `None` when nothing is cached. The stamp is taken first, so a file that changes meanwhile counts as new.
fn build(cache: &Cache, kind: SystemKind) -> Option<SearchIndex> {
    let mut text = SearchText::new(&cache.stamp());

    for tree in cache.trees(kind.into()) {
        push_options(&mut text, cache, &tree);
    }

    let packages = cache.packages();

    for package in packages.iter().flat_map(PackageIndex::iter) {
        if let Ok(attr) = package.attr.as_str().parse() {
            text.push(&Hit::Package(attr), &package.version, &package.description);
        }
    }

    let written = text.as_str().to_owned();
    let index = text.into_index().filter(|index| !index.is_empty())?;

    cache.store_search_index(&written);
    Some(index)
}

fn push_options(text: &mut SearchText, cache: &Cache, tree: &OptionSource) {
    let Some(options) = cache.options(tree) else {
        return;
    };

    let values = cache.values(tree).unwrap_or_default();

    for option in options.iter() {
        let Some(hit) = hit_of(tree, option.name.as_str()) else {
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

fn hit_of(tree: &OptionSource, name: &str) -> Option<Hit> {
    match tree {
        OptionSource::System | OptionSource::Home => Some(Hit::Option(name.parse().ok()?)),
        OptionSource::HomeManager(user) => format!("home:{user}:{name}").parse().ok(),
    }
}

pub fn lock<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests;
