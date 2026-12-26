//! The closure one package after the other, in both directions.

use core::cmp::Reverse;
use std::collections::{HashMap, HashSet, VecDeque};

use petgraph::Direction;
use petgraph::graph::NodeIndex;

use super::{Closure, Package};
use crate::name::file_name;
use crate::origin::Origin;

/// Which packages come after a package.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Way {
    /// Those that refer to it.
    #[default]
    Users,
    /// Those that it refers to.
    Needs,
    /// Those that would go away with it, each after the closest package that keeps it.
    Kept,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node<'a> {
    pub package: &'a Package,
    /// Set when this very path belongs to a known part of the configuration.
    pub origin: Option<Origin>,
    /// A list of packages in the configuration names it.
    pub listed: bool,
}

impl Closure {
    #[must_use = "only looks up the package"]
    pub fn package(&self, path: &str) -> Option<&Package> {
        self.ids.get(path).map(|id| &self.graph[*id])
    }

    /// Of several with the name, the main output that is on a list or else has the most users. An empty
    /// `release` fits any.
    #[must_use = "only looks up the package"]
    pub fn find(&self, name: &str, release: &str) -> Option<&Package> {
        self.packages()
            .filter(|package| package.name.name == name)
            .filter(|package| release.is_empty() || package.name.release() == release)
            .min_by_key(|package| {
                (
                    !package.name.output.is_empty(),
                    !self.node(&package.path).is_some_and(|node| node.listed),
                    Reverse(package.users),
                    Reverse(package.freed),
                )
            })
    }

    #[must_use = "only looks up the package"]
    pub fn node(&self, path: &str) -> Option<Node<'_>> {
        let id = *self.ids.get(path)?;

        Some(Node {
            package: &self.graph[id],
            origin: self.own_origin(id),
            listed: self
                .users(id)
                .filter_map(|user| self.own_origin(user))
                .any(|origin| origin.is_list()),
        })
    }

    /// What comes directly after `path`: known origins first, then what frees the most.
    #[must_use = "only looks up the packages"]
    pub fn next(&self, path: &str, way: Way) -> Vec<&Package> {
        let Some(from) = self.ids.get(path) else {
            return Vec::new();
        };

        let mut next = self.after(*from, way);

        next.sort_by_cached_key(|id| {
            let origin = self.own_origin(*id);
            let package = &self.graph[*id];
            (
                origin.is_none(),
                origin,
                Reverse(package.freed),
                &package.path,
            )
        });

        next.into_iter().map(|id| &self.graph[id]).collect()
    }

    /// Everything that comes after `path` at some point.
    pub fn reached(&self, path: &str, way: Way) -> impl Iterator<Item = &Package> {
        let start = self.ids.get(path).copied();

        start
            .map(|start| walk(start, |id| self.after(id, way)))
            .unwrap_or_default()
            .into_keys()
            .filter(move |id| Some(*id) != start)
            .map(|id| &self.graph[id])
    }

    /// The paths on all ways from one package to the other, both included. Empty without a way.
    #[must_use = "only looks up the paths"]
    pub fn between(&self, from: &str, to: &str, way: Way) -> HashSet<&str> {
        let (Some(from), Some(to)) = (self.ids.get(from), self.ids.get(to)) else {
            return HashSet::new();
        };

        let below = walk(*from, |id| self.after(id, way));
        let above = walk(*to, |id| self.before(id, way));

        below
            .into_keys()
            .filter(|id| above.contains_key(id))
            .map(|id| self.graph[id].path.as_str())
            .collect()
    }

    /// One of the shortest ways, both ends included. Empty without a way.
    #[must_use = "only looks up the paths"]
    pub fn shortest(&self, from: &str, to: &str, way: Way) -> Vec<&str> {
        let (Some(from), Some(to)) = (self.ids.get(from), self.ids.get(to)) else {
            return Vec::new();
        };

        let came_from = walk(*from, |id| self.after(id, way));

        if !came_from.contains_key(to) {
            return Vec::new();
        }

        let mut route: Vec<&str> =
            core::iter::successors(Some(*to), |id| came_from.get(id).copied().flatten())
                .map(|id| self.graph[id].path.as_str())
                .collect();

        route.reverse();
        route
    }

    fn after(&self, id: NodeIndex, way: Way) -> Vec<NodeIndex> {
        match way {
            Way::Users => self.users(id).collect(),
            Way::Needs => self.needs(id),
            Way::Kept => self.kept.get(&id).cloned().unwrap_or_default(),
        }
    }

    fn before(&self, id: NodeIndex, way: Way) -> Vec<NodeIndex> {
        match way {
            Way::Users => self.needs(id),
            Way::Needs => self.users(id).collect(),
            Way::Kept => self.keeper.get(&id).copied().into_iter().collect(),
        }
    }

    fn needs(&self, id: NodeIndex) -> Vec<NodeIndex> {
        self.graph
            .neighbors_directed(id, Direction::Outgoing)
            .collect()
    }

    fn own_origin(&self, id: NodeIndex) -> Option<Origin> {
        let name = file_name(&self.graph[id].path);

        // Only this name means something else in a profile, and the way up costs time.
        let in_system = name != "user-environment" || self.is_in_system(&self.above(id));
        Origin::known(name, in_system)
    }
}

/// Everything that `next` leads to from `start`, each with what it was reached from first.
fn walk(
    start: NodeIndex,
    next: impl Fn(NodeIndex) -> Vec<NodeIndex>,
) -> HashMap<NodeIndex, Option<NodeIndex>> {
    let mut came_from = HashMap::from([(start, None)]);
    let mut waiting = VecDeque::from([start]);

    while let Some(at) = waiting.pop_front() {
        for id in next(at) {
            came_from.entry(id).or_insert_with(|| {
                waiting.push_back(id);
                Some(at)
            });
        }
    }

    came_from
}

#[cfg(test)]
mod tests;
