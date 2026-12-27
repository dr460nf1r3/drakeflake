//! What keeps store paths alive, how much each of them holds and what a cleanup would take.

use core::time::Duration;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_exec::{Context, Invocation};

use crate::error::ClosureError;
use crate::generations::Retention;
use crate::links::{Holder, Link, Places, parse};
use crate::read::checked;
use crate::store::Store;

const TIMEOUT: Duration = Duration::from_mins(1);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keeper {
    pub holder: Holder,
    pub links: Vec<Link>,
    /// What the store could free without it. The files on disk take less when the store is deduplicated.
    pub alone: u64,
}

/// What the program behind a cleanup removes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reach {
    /// nh: generations of every profile and, unless they are spared, dev shells and build results.
    Nh { spared: Vec<String> },
    /// Without nh only the generations of these profiles go, and never one that is in use.
    Profiles {
        profiles: Vec<PathBuf>,
        spared: Vec<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DevShells {
    Clean,
    Keep,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cleanup {
    pub reach: Reach,
    pub retention: Retention,
    pub shells: DevShells,
    /// Seconds since the epoch.
    pub now: u64,
}

#[derive(Debug)]
pub struct Keepers {
    store: Arc<Store>,
    list: Vec<Keeper>,
    unused: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Preview<'a> {
    /// How many of the newest generations stay, which can be more than asked for.
    pub keep: u32,
    pub parts: Vec<(&'a Holder, Vec<&'a Link>)>,
    /// With what nothing uses already.
    pub freed: u64,
}

impl Keepers {
    /// `known` is read again only when a link points at a path it lacks.
    pub fn read(
        exec: &Context,
        places: &Places,
        known: Option<Arc<Store>>,
    ) -> Result<Self, ClosureError> {
        let roots = Invocation::new("nix-store", ["--gc", "--print-roots"], TIMEOUT)
            .failure(log::Level::Debug);

        let answer = checked(exec.run(roots)?)?;

        let groups = group(answer.stdout(), places);

        let store = known
            .filter(|store| store.knows(groups.values().flatten().map(|link| link.target.as_str())))
            .map_or_else(|| Store::read(exec).map(Arc::new), Ok)?;

        Ok(Self::new(store, groups))
    }

    fn new(store: Arc<Store>, groups: BTreeMap<Holder, Vec<Link>>) -> Self {
        let targets: Vec<Vec<&str>> = groups
            .values()
            .map(|links| links.iter().map(|link| link.target.as_str()).collect())
            .collect();

        let alone = store.alone(&targets);
        let unused = store.unused(targets.into_iter().flatten());

        let mut list: Vec<Keeper> = groups
            .into_iter()
            .zip(alone)
            .map(|((holder, links), alone)| Keeper {
                holder,
                links,
                alone,
            })
            .collect();

        list.sort_by_key(|keeper| core::cmp::Reverse(keeper.alone));

        Self {
            store,
            list,
            unused,
        }
    }

    #[must_use = "only shares the store"]
    pub fn store(&self) -> Arc<Store> {
        Arc::clone(&self.store)
    }

    /// The one that alone keeps the most comes first.
    #[must_use = "only reads the list"]
    pub fn list(&self) -> &[Keeper] {
        &self.list
    }

    /// What the next garbage collection frees even if everything here stays.
    #[must_use = "only reads the size"]
    pub const fn unused(&self) -> u64 {
        self.unused
    }

    #[must_use = "only calculates, nothing is removed"]
    pub fn preview(&self, cleanup: &Cleanup) -> Preview<'_> {
        let cleanup = &self.sparing(cleanup);

        // The program may drop the link itself, but what it points at stays.
        let pinned: HashSet<&str> = self
            .list
            .iter()
            .filter(|keeper| matches!(keeper.holder, Holder::Pin(_)))
            .flat_map(|keeper| &keeper.links)
            .map(|link| link.target.as_str())
            .collect();

        let parts: Vec<(&Holder, Vec<&Link>)> = self
            .list
            .iter()
            .map(|keeper| {
                let mut going = going(keeper, cleanup);
                going.retain(|link| !pinned.contains(link.target.as_str()));
                (&keeper.holder, going)
            })
            .filter(|(_, links)| !links.is_empty())
            .collect();

        let gone: HashSet<&Path> = parts
            .iter()
            .flat_map(|(_, links)| links.iter().map(|link| link.path.as_path()))
            .collect();

        let staying = self
            .list
            .iter()
            .flat_map(|keeper| &keeper.links)
            .filter(|link| !gone.contains(&link.path.as_path()))
            .map(|link| link.target.as_str());

        let freed = self.store.unused(staying);

        Preview {
            keep: cleanup.retention.keep,
            parts,
            freed,
        }
    }

    fn sparing(&self, cleanup: &Cleanup) -> Cleanup {
        let mut cleanup = cleanup.clone();

        if let Reach::Nh { spared } = &cleanup.reach {
            cleanup.retention = self
                .list
                .iter()
                .fold(cleanup.retention, |retention, keeper| {
                    match &keeper.holder {
                        Holder::Profile(profile) => {
                            retention.sparing(profile, &keeper.links, spared, cleanup.now)
                        }
                        Holder::DevShell(_)
                        | Holder::Result(_)
                        | Holder::Pin(_)
                        | Holder::Tried
                        | Holder::Other(_)
                        | Holder::Running => retention,
                    }
                });
        }

        cleanup
    }
}

fn going<'a>(keeper: &'a Keeper, cleanup: &Cleanup) -> Vec<&'a Link> {
    let Cleanup {
        ref reach,
        retention,
        shells,
        now,
    } = *cleanup;

    let old = || {
        keeper
            .links
            .iter()
            .filter(|link| {
                link.modified
                    .is_some_and(|modified| !retention.is_recent(modified, now))
            })
            .collect()
    };

    match (&keeper.holder, reach) {
        (Holder::Profile(profile), Reach::Nh { spared: _ }) => {
            retention.doomed(profile, &keeper.links, now)
        }
        (Holder::Profile(profile), Reach::Profiles { profiles, spared })
            if profiles.contains(profile) =>
        {
            let mut going = retention.doomed(profile, &keeper.links, now);
            going.retain(|link| !spared.contains(&link.target));
            going
        }
        (Holder::DevShell(_), Reach::Nh { spared: _ }) if shells == DevShells::Clean => old(),
        (Holder::Result(_), Reach::Nh { spared: _ }) => old(),
        (
            Holder::Profile(_)
            | Holder::DevShell(_)
            | Holder::Result(_)
            | Holder::Pin(_)
            | Holder::Tried
            | Holder::Other(_)
            | Holder::Running,
            Reach::Nh { spared: _ }
            | Reach::Profiles {
                profiles: _,
                spared: _,
            },
        ) => Vec::new(),
    }
}

fn group(roots: &str, places: &Places) -> BTreeMap<Holder, Vec<Link>> {
    let mut groups: BTreeMap<Holder, Vec<Link>> = BTreeMap::new();
    let mut running = HashSet::new();

    for (link, target) in roots.lines().filter_map(parse) {
        let holder = Holder::of(&link, places);

        let link = if holder == Holder::Running {
            // Nix lists every process on its own, which are tens of thousands of lines.
            if !running.insert(target) {
                continue;
            }

            Link {
                path: PathBuf::from(link),
                target: target.to_owned(),
                modified: None,
            }
        } else {
            Link::new(PathBuf::from(link), target.to_owned())
        };

        groups.entry(holder).or_default().push(link);
    }

    groups
}

#[cfg(test)]
mod tests;
