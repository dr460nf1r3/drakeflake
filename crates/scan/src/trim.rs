use crate::{ScanLimits, ScanNode};

/// Level by level so one huge subtree cannot use up the node budget.
pub fn trim(root: &mut ScanNode, limits: &ScanLimits) {
    let mut listed = 0_usize;
    let mut level: Vec<&mut ScanNode> = vec![root];

    for depth in 0..=limits.depth {
        let mut next = Vec::new();

        for node in level {
            if depth >= limits.depth {
                node.hidden = node
                    .hidden
                    .saturating_add(u64::try_from(node.children.len()).unwrap_or(u64::MAX));
                node.children.clear();
                continue;
            }

            let allowed = limits.per_dir.min(limits.nodes.saturating_sub(listed));

            if node.children.len() > allowed {
                node.children.sort_by(|one, other| {
                    other
                        .size
                        .cmp(&one.size)
                        .then_with(|| one.name.cmp(&other.name))
                });
                node.hidden = node.hidden.saturating_add(
                    u64::try_from(node.children.len() - allowed).unwrap_or(u64::MAX),
                );
                node.children.truncate(allowed);
            }

            listed += node.children.len();
            node.children
                .sort_by(|one, other| one.name.cmp(&other.name));
            next.extend(node.children.iter_mut());
        }

        level = next;
    }
}
