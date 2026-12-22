//! What a reboot removes: the scan minus what the impermanence module keeps.

#[cfg(test)]
mod tests;

use std::collections::HashSet;

use crate::{EntryKind, ScanNode};

#[derive(Debug, Default)]
pub struct Kept<'a> {
    dirs: HashSet<&'a str>,
    files: HashSet<&'a str>,
}

impl<'a> FromIterator<(&'a str, EntryKind)> for Kept<'a> {
    /// A kept folder keeps everything below it. Any other kind keeps only itself.
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = (&'a str, EntryKind)>,
    {
        let mut kept = Self::default();

        for (path, kind) in iter {
            let set = match kind {
                EntryKind::Dir => &mut kept.dirs,
                EntryKind::File | EntryKind::Link | EntryKind::Other => &mut kept.files,
            };

            set.insert(path);
        }

        kept
    }
}

impl Kept<'_> {
    #[must_use = "the check has no other effect"]
    pub fn contains(&self, path: &str) -> bool {
        let mut ancestors = core::iter::successors(Some(path), |at| {
            let cut = at.rfind('/')?;

            at.get(..cut)
        });

        self.files.contains(path) || ancestors.any(|at| self.dirs.contains(at))
    }
}

#[must_use = "only builds the path"]
pub fn child_path(parent: &str, name: &str) -> String {
    if parent.ends_with('/') {
        format!("{parent}{name}")
    } else {
        format!("{parent}/{name}")
    }
}

/// `None` when `path` is kept, or when every entry below it is.
#[must_use = "the tree is only copied"]
pub fn without_kept(node: &ScanNode, path: &str, kept: &Kept<'_>) -> Option<ScanNode> {
    if kept.contains(path) {
        return None;
    }

    let mut out = ScanNode {
        name: node.name.clone(),
        kind: node.kind,
        size: node.size,
        files: node.files,
        children: Vec::with_capacity(node.children.len()),
        hidden: node.hidden,
        denied: node.denied,
    };

    for child in &node.children {
        let remaining = without_kept(child, &child_path(path, &child.name), kept);
        let (size, files) = remaining
            .as_ref()
            .map_or((0, 0), |left| (left.size, left.files));

        out.size = out.size.saturating_sub(child.size.saturating_sub(size));
        out.files = out.files.saturating_sub(child.files.saturating_sub(files));
        out.children.extend(remaining);
    }

    let emptied = !node.children.is_empty()
        && out.children.is_empty()
        && out.files == 0
        && node.hidden == 0
        && !node.denied;

    (!emptied).then_some(out)
}
