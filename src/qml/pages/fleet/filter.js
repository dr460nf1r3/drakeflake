.pragma library

// A node shows when its name or one of its tags contains the query, and it carries the chosen tag.
function matches(node, query, tag) {
    const wanted = query.trim().toLowerCase();
    const tags = node.tags || [];
    const named = wanted.length === 0 || node.name.toLowerCase().includes(wanted) || tags.some(each => each.toLowerCase().includes(wanted));
    return named && (tag.length === 0 || tags.includes(tag));
}

function visible(nodes, query, tag) {
    return nodes.filter(node => matches(node, query, tag));
}
