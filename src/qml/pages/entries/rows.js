.pragma library

function draftsBelow(drafts, entry) {
    return Object.keys(drafts).filter(key => drafts[key].name === entry || drafts[key].name.startsWith(entry + "."));
}

// The first part of `name` below `parentName`, as Nix writes it.
function entryOf(parentName, name) {
    const found = name.startsWith(parentName + ".") ? /^("(?:[^"\\]|\\.)*"|[^."]+)/.exec(name.slice(parentName.length + 1)) : null;
    return found ? parentName + "." + found[1] : "";
}

function labelOf(parentName, entry) {
    const part = entry.slice(parentName.length + 1);
    return part.startsWith("\"") ? part.slice(1, -1).replace(/\\(.)/g, "$1") : part;
}

// One row per entry, whether the evaluation, the generated file, a staged change or a draft knows it.
function merged(parentName, evaluated, changed, drafts) {
    const rows = {};

    const row = (option, label) => {
        if (!rows[option])
            rows[option] = {
                option: option,
                label: label,
                locations: [],
                evaluated: false,
                managed: false,
                staged: false,
                removed: false,
                risk: "none",
                drafts: 0
            };
        return rows[option];
    };

    for (const entry of evaluated)
        Object.assign(row(entry.option, entry.label), {
            locations: entry.locations,
            evaluated: true
        });

    for (const entry of changed)
        Object.assign(row(entry.option, entry.label), entry);

    for (const draft of Object.values(drafts)) {
        const option = entryOf(parentName, draft.name);

        if (option.length > 0)
            row(option, labelOf(parentName, option)).drafts += 1;
    }

    return Object.values(rows).sort((a, b) => a.label.localeCompare(b.label));
}

function isOwn(row) {
    return row.locations.length > 0 || row.managed || row.staged || row.removed || row.drafts > 0;
}

function shown(rows, onlyOwn, query) {
    const needle = query.trim().toLowerCase();
    return rows.filter(row => (!onlyOwn || isOwn(row)) && row.label.toLowerCase().includes(needle));
}
