mod walk;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

use petgraph::Direction;
use petgraph::algo::{dijkstra, dominators};
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::visit::{DfsPostOrder, Walker as _};
pub use walk::{Node, Way};

use crate::name::{StoreName, file_name};
use crate::origin::Origin;
use crate::read::PathInfo;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub path: String,
    pub name: StoreName,
    pub size: u64,
    /// What the store could free without it: its own size and that of everything only it needs.
    pub freed: u64,
    /// The system itself, which nothing can free.
    pub system: bool,
    /// How many others refer to it directly.
    pub users: usize,
    /// Another version of it is there too.
    pub several: bool,
    /// The derivation, when this machine built it. A download with a known hash is no build.
    pub built_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reasons {
    /// From the root down to the package itself. Those with a known origin come first, then the shortest.
    pub chains: Vec<(Origin, Vec<String>)>,
    /// How many more direct users there are.
    pub more: usize,
}

#[derive(Debug, Default)]
pub struct Closure {
    graph: DiGraph<Package, ()>,
    ids: HashMap<String, NodeIndex>,
    depth: HashMap<NodeIndex, usize>,
    /// The closest package without which nothing would need it.
    keeper: HashMap<NodeIndex, NodeIndex>,
    kept: HashMap<NodeIndex, Vec<NodeIndex>>,
    system: Option<NodeIndex>,
}

impl Closure {
    pub(crate) fn new(infos: &BTreeMap<String, PathInfo>, roots: &[PathBuf]) -> Self {
        let mut graph = DiGraph::with_capacity(infos.len() + 1, 0);

        let ids: HashMap<String, NodeIndex> = infos
            .iter()
            .map(|(path, info)| (path.clone(), graph.add_node(Package::new(path, info))))
            .collect();

        for (path, info) in infos {
            for needed in info.references.iter().filter(|needed| *needed != path) {
                if let (Some(from), Some(to)) = (ids.get(path), ids.get(needed)) {
                    graph.add_edge(*from, *to, ());
                }
            }
        }

        let roots: Vec<NodeIndex> = roots
            .iter()
            .filter_map(|root| ids.get(root.to_str()?).copied())
            .collect();

        let mut closure = Self {
            depth: HashMap::new(),
            keeper: HashMap::new(),
            kept: HashMap::new(),
            system: roots.first().copied(),
            graph,
            ids,
        };

        if let Some(system) = closure.system {
            closure.graph[system].system = true;
        }

        closure.count_users();
        closure.mark_several_versions();
        closure.measure(&roots);
        closure
    }

    fn count_users(&mut self) {
        for id in self.graph.node_indices() {
            self.graph[id].users = self
                .graph
                .neighbors_directed(id, Direction::Incoming)
                .count();
        }
    }

    fn mark_several_versions(&mut self) {
        let mut versions: HashMap<String, HashSet<String>> = HashMap::new();

        for name in self.packages().map(|package| &package.name) {
            if name.is_versioned() {
                versions
                    .entry(name.name.clone())
                    .or_default()
                    .insert(name.release().to_owned());
            }
        }

        for package in self.graph.node_weights_mut() {
            package.several = versions
                .get(&package.name.name)
                .is_some_and(|versions| versions.len() > 1);
        }
    }

    fn measure(&mut self, roots: &[NodeIndex]) {
        let top = self.graph.add_node(Package::new("", &PathInfo::default()));

        for root in roots {
            self.graph.add_edge(top, *root, ());
        }

        self.depth = dijkstra(&self.graph, top, None, |_| 1)
            .into_iter()
            .collect();

        let keepers = dominators::simple_fast(&self.graph, top);
        let order: Vec<NodeIndex> = DfsPostOrder::new(&self.graph, top)
            .iter(&self.graph)
            .collect();

        // A keeper comes after everything it keeps, so its sum is complete when it is passed on.
        for id in order {
            if let Some(keeper) = keepers.immediate_dominator(id) {
                let freed = self.graph[id].freed;
                self.graph[keeper].freed += freed;

                if keeper != top {
                    self.keeper.insert(id, keeper);
                    self.kept.entry(keeper).or_default().push(id);
                }
            }
        }

        self.graph.remove_node(top);
    }

    pub fn packages(&self) -> impl Iterator<Item = &Package> {
        self.graph.node_weights()
    }

    #[must_use = "only adds up the sizes"]
    pub fn total(&self) -> u64 {
        self.packages().map(|package| package.size).sum()
    }

    /// One chain for each direct user of `path`, at most `limit`. A root has none.
    #[must_use = "only looks up the chains"]
    pub fn reasons(&self, path: &str, limit: usize) -> Option<Reasons> {
        let id = *self.ids.get(path)?;
        let mut chains: Vec<_> = self.users(id).map(|user| self.chain(user, id)).collect();

        chains.sort_by_cached_key(|(origin, chain)| {
            (*origin == Origin::System, chain.len(), chain.clone())
        });

        let more = chains.len().saturating_sub(limit);
        chains.truncate(limit);

        Some(Reasons { chains, more })
    }

    fn users(&self, id: NodeIndex) -> impl Iterator<Item = NodeIndex> {
        self.graph.neighbors_directed(id, Direction::Incoming)
    }

    /// The shortest way from a root down to `user`.
    fn above(&self, user: NodeIndex) -> Vec<NodeIndex> {
        let mut above: Vec<NodeIndex> = core::iter::successors(Some(user), |at| {
            // Depth 1 is a root. One that another root needs would lead on into that one.
            (self.depth.get(at) > Some(&1))
                .then(|| self.users(*at).min_by_key(|other| self.depth.get(other)))
                .flatten()
        })
        .collect();

        above.reverse();
        above
    }

    fn is_in_system(&self, above: &[NodeIndex]) -> bool {
        self.system == above.first().copied()
    }

    fn chain(&self, user: NodeIndex, id: NodeIndex) -> (Origin, Vec<String>) {
        let above = self.above(user);
        let name = |part: &NodeIndex| file_name(&self.graph[*part].path);
        let in_system = self.is_in_system(&above);

        (
            Origin::of(above.iter().map(name), in_system),
            above
                .iter()
                .chain([&id])
                .map(|part| name(part).to_owned())
                .collect(),
        )
    }
}

impl Package {
    fn new(path: &str, info: &PathInfo) -> Self {
        Self {
            path: path.to_owned(),
            name: StoreName::of(path),
            size: info.nar_size,
            freed: info.nar_size,
            system: false,
            users: 0,
            several: false,
            built_by: info.deriver.clone(),
        }
    }
}

#[cfg(test)]
mod tests;
