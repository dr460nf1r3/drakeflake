//! Which rows are open.

use std::collections::HashMap;

use drakeflake_closure::{Package, Way};

use super::{DependenciesModel, Pair};

/// A library can have hundreds of users.
const PAGE: usize = 50;

/// An open row.
#[derive(Debug)]
pub(super) struct Branch {
    /// How many of its children are listed.
    pub(super) shown: usize,
    /// Those of its children that are open, by path.
    pub(super) open: HashMap<String, Self>,
}

impl Default for Branch {
    fn default() -> Self {
        Self {
            shown: PAGE,
            open: HashMap::new(),
        }
    }
}

impl Branch {
    fn at(&mut self, trail: &[String]) -> Option<&mut Self> {
        trail
            .iter()
            .try_fold(self, |branch, path| branch.open.get_mut(path))
    }
}

impl DependenciesModel {
    /// Folds everything but the package itself.
    pub(super) fn start_anew(&mut self) {
        self.top = Branch::default();
        self.target = None;

        if let Some(start) = self.start.clone() {
            self.unfold(vec![start]);
        }
    }

    /// Folds an open row, opens a closed one, and lists more for the row that says how many are left.
    pub(super) fn toggle_row(&mut self, row: usize) {
        let trail = self.trail(row);

        let Some((path, above)) = trail.split_last() else {
            return;
        };

        let Some(parent) = self.top.at(above) else {
            return;
        };

        if path.is_empty() {
            parent.shown += PAGE;
            return;
        }

        if parent.open.remove(path).is_none() {
            self.unfold(trail);
        }
    }

    /// Opens a row, and goes on while there is only one way.
    fn unfold(&mut self, mut trail: Vec<String>) {
        while let Some((path, above)) = trail.split_last() {
            if let Some(parent) = self.top.at(above) {
                parent.open.insert(path.clone(), Branch::default());
            }

            match self.children(path).as_slice() {
                [only] if !trail.contains(&only.path) => {
                    let next = only.path.clone();
                    trail.push(next);
                }
                _ => return,
            }
        }
    }

    pub(super) fn open_route(&mut self, target: &str) {
        let Some((closure, start)) = self.closure().zip(self.start.as_ref()) else {
            return;
        };

        let route = closure.shortest(start, target, self.way);
        let mut top = Branch::default();
        let mut at = &mut top;

        for (path, next) in route.iter().zip(route.iter().skip(1)) {
            let position = self
                .children(path)
                .iter()
                .position(|child| child.path == *next)
                .unwrap_or_default();

            at = at.open.entry((*path).to_owned()).or_default();

            // The row has to be there when the other ways are shown again, too.
            at.shown = (position + 1).next_multiple_of(PAGE);
        }

        if route.len() > 1 {
            self.top = top;
            self.target = Some(target.to_owned());
        }
    }

    pub(super) fn pair_of(&self, row: usize) -> Option<Pair> {
        match self.trail(row).as_slice() {
            [.., parent, path] if !path.is_empty() => Some(self.pair(parent, path)),
            _ => None,
        }
    }

    /// `path` comes after `parent` in the tree, which goes against the references on the way up.
    pub(super) fn pair(&self, parent: &str, path: &str) -> Pair {
        match self.way {
            Way::Users => (path.to_owned(), parent.to_owned()),
            Way::Needs | Way::Kept => (parent.to_owned(), path.to_owned()),
        }
    }

    fn children(&self, path: &str) -> Vec<&Package> {
        self.closure()
            .map(|closure| closure.next(path, self.way))
            .unwrap_or_default()
    }

    /// The paths from the start down to a row.
    fn trail(&self, row: usize) -> Vec<String> {
        let mut trail = Vec::new();
        let mut depth = i32::MAX;

        for above in self.rows.iter().take(row + 1).rev() {
            if above.depth < depth {
                depth = above.depth;
                trail.push(above.path.clone());
            }
        }

        trail.reverse();
        trail
    }
}
