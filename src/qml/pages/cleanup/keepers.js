.pragma library

function baseName(path) {
    return path.split("/").pop() || path;
}

function profileTitle(path) {
    switch (baseName(path)) {
    case "system":
        return qsTr("System Generations");
    case "home-manager":
        return qsTr("Home Manager Generations");
    case "profile":
        return qsTr("User Profile Generations");
    case "channels":
        return qsTr("Channel Generations");
    default:
        return qsTr("Generations of %1").arg(baseName(path));
    }
}

function title(row) {
    switch (row.kind) {
    case "profile":
        return profileTitle(row.path);
    case "tried":
        return qsTr("Tried Packages");
    case "running":
        return qsTr("Running Programs");
    case "result":
    case "pin":
        return row.name;
    default:
        return baseName(row.path);
    }
}

function kind(row) {
    switch (row.kind) {
    case "profile":
        return row.count === 1 ? qsTr("1 generation") : qsTr("%1 generations").arg(row.count);
    case "shell":
        return qsTr("Dev shell");
    case "result":
        return qsTr("Build result");
    case "pin":
        return qsTr("Its own link is gone");
    case "tried":
        return row.count === 1 ? qsTr("1 package") : qsTr("%1 packages").arg(row.count);
    case "running":
        return row.count === 1 ? qsTr("1 store path in use") : qsTr("%1 store paths in use").arg(row.count);
    default:
        return qsTr("Link");
    }
}

function previewLine(part) {
    switch (part.kind) {
    case "profile":
        return qsTr("%1: %2").arg(profileTitle(part.path)).arg(part.generations.join(", "));
    case "shell":
        return qsTr("Dev shell: %1").arg(part.path);
    default:
        return qsTr("Build result: %1").arg(part.path);
    }
}

function summary(preview, size) {
    const generations = preview.parts.filter(part => part.kind === "profile").reduce((sum, part) => sum + part.count, 0);
    const shells = preview.parts.filter(part => part.kind === "shell").length;
    const results = preview.parts.filter(part => part.kind === "result").length;
    const parts = [];

    if (generations > 0)
        parts.push(generations === 1 ? qsTr("1 generation") : qsTr("%1 generations").arg(generations));
    if (shells > 0)
        parts.push(shells === 1 ? qsTr("1 dev shell") : qsTr("%1 dev shells").arg(shells));
    if (results > 0)
        parts.push(results === 1 ? qsTr("1 build result") : qsTr("%1 build results").arg(results));

    if (parts.length === 0)
        return qsTr("Nothing is old enough to go. Unused store paths free up to %1.").arg(size);

    return qsTr("Removes %1 and frees up to %2.").arg(parts.join(", ")).arg(size);
}
