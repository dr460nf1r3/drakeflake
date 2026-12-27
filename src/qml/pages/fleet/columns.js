.pragma library
.import "../../main/helpers.js" as Helpers
.import "status.js" as Status

// Widths in grid units. A column fits its widest cell within these limits.
function columns() {
    return [
        {
            id: "node",
            title: qsTr("Node"),
            min: 6,
            max: 14
        },
        {
            id: "target",
            title: qsTr("Target"),
            min: 5,
            max: 14
        },
        {
            id: "tags",
            title: qsTr("Tags"),
            min: 3,
            max: 12
        },
        {
            id: "online",
            title: qsTr("Online"),
            min: 4,
            max: 14
        },
        {
            id: "state",
            title: qsTr("State"),
            min: 4,
            max: 16
        },
        {
            id: "failed",
            title: qsTr("Failed Units"),
            min: 3,
            max: 6
        },
        {
            id: "sync",
            title: qsTr("In Sync"),
            min: 3,
            max: 9
        },
        {
            id: "test_live",
            title: qsTr("Test Live"),
            min: 3,
            max: 6
        },
        {
            id: "reboot",
            title: qsTr("Reboot"),
            min: 3,
            max: 6
        },
        {
            id: "commit",
            title: qsTr("Commit"),
            min: 3,
            max: 9
        },
        {
            id: "kernel",
            title: qsTr("Kernel"),
            min: 3,
            max: 8
        },
        {
            id: "deployed",
            title: qsTr("Last Deploy"),
            min: 4,
            max: 10
        },
        {
            id: "uptime",
            title: qsTr("Uptime"),
            min: 3,
            max: 7
        },
        {
            id: "nixpkgs",
            title: qsTr("nixpkgs"),
            min: 3,
            max: 9
        },
        {
            id: "disk",
            title: qsTr("Disk"),
            min: 4,
            max: 14
        },
        {
            id: "checked",
            title: qsTr("Last Checked"),
            min: 4,
            max: 10
        }
    ];
}

// Highest first. The action cell sits between In Sync and Failed Units in the owner's order, and
// like the first two it always shows, so its width is reserved before any column is fitted.
function priority() {
    return ["node", "online", "state", "sync", "failed", "reboot", "test_live", "target", "deployed", "tags", "commit", "kernel", "uptime", "nixpkgs", "disk", "checked"];
}

function alwaysShown(column) {
    return column === "node" || column === "online";
}

function filled(column, rows) {
    if (alwaysShown(column) || column === "state" || rows.length === 0)
        return true;
    if (column === "tags")
        return rows.some(row => row.tags?.length > 0);
    return rows.some(row => cell(column, row).known);
}

// The columns that fit `available` at their full width, in the order of columns(). The first
// column by priority that does not fit ends the list, so a column never shows while one ranked
// above it is hidden. Each column costs its width plus one `spacing`.
function fitting(widths, available, spacing, rows) {
    let used = 0;
    const shown = [];
    for (const column of priority().filter(column => filled(column, rows))) {
        const need = (widths[column] || 0) + spacing;
        if (!alwaysShown(column) && used + need > available)
            break;
        used += need;
        shown.push(column);
    }
    return columns().map(column => column.id).filter(column => shown.includes(column));
}

// One labelled value per column for the row details, so a hidden column loses nothing.
function valueText(column, row) {
    switch (column) {
    case "node":
        return row.this_machine === true ? qsTr("%1 (this machine)").arg(row.name) : row.name;
    case "tags":
        return (row.tags || []).length > 0 ? row.tags.join(", ") : unknown().text;
    case "online":
        return texts("online", row).join(", ");
    case "state":
        return Status.stateTexts(row).join(", ") || unknown().text;
    case "commit":
        return row.reach === "online" ? Status.commit(row) || unknown().text : unknown().text;
    case "nixpkgs":
        return row.reach === "online" ? Status.nixpkgs(row) || unknown().text : unknown().text;
    default:
        return cell(column, row).text;
    }
}

// A cell whose value is not known. It reads differently from "no".
function unknown() {
    return {
        text: "—",
        tone: "",
        known: false
    };
}

function plain(text) {
    return text.length > 0 ? {
        text: text,
        tone: "",
        known: true
    } : unknown();
}

function tagged(text, tone) {
    return {
        text: text,
        tone: tone,
        known: true
    };
}

function commitCell(row) {
    const revision = Helpers.shortRev(row.revision || "");
    switch (row.commit) {
    case "matches":
        return tagged(qsTr("matches"), "positive");
    case "dirty":
        return tagged(qsTr("uncommitted"), "warning");
    case "differs":
        return tagged(revision, "negative");
    case "not_recorded":
        return tagged(qsTr("not recorded"), "neutral");
    default:
        return plain(revision);
    }
}

function nixpkgsCell(row) {
    const revision = Helpers.shortRev(row.nixpkgs_revision || "");
    switch (row.nixpkgs) {
    case "matches":
        return tagged(qsTr("matches"), "positive");
    case "differs":
        return tagged(revision, "negative");
    default:
        return plain(revision);
    }
}

function yesNo(value, yes, yesTone) {
    switch (value) {
    case "yes":
    case "needed":
        return tagged(yes, yesTone);
    case "no":
        return tagged(qsTr("no"), "neutral");
    default:
        return unknown();
    }
}

function syncCell(inSync) {
    switch (inSync) {
    case "yes":
        return tagged(qsTr("in sync"), "positive");
    case "same":
        return tagged(qsTr("no changes"), "positive");
    case "no":
        return tagged(qsTr("out of sync"), "warning");
    case "not_evaluated":
        return tagged(qsTr("does not evaluate"), "negative");
    default:
        return unknown();
    }
}

// The text of the plain cells. The cells with controls or several tags build their own.
function cell(column, row) {
    const online = row.reach === "online";
    switch (column) {
    case "target":
        if (row.target.length > 0 || row.broken === true)
            return plain(row.target);
        return tagged(qsTr("local only"), "");
    case "failed":
        if (!online)
            return unknown();
        return tagged(String((row.failed_units || []).length), (row.failed_units || []).length > 0 ? "negative" : "neutral");
    case "sync":
        // The State cell already says that a broken node does not evaluate.
        return row.broken === true ? unknown() : syncCell(row.in_sync || "");
    case "test_live":
        return online ? yesNo(row.test_live, qsTr("live"), "warning") : unknown();
    case "reboot":
        return online ? yesNo(row.reboot, qsTr("needed"), "warning") : unknown();
    case "commit":
        return online ? commitCell(row) : unknown();
    case "kernel":
        return online ? plain(row.kernel || "") : unknown();
    case "deployed":
        return online && Status.known(row.deployed) && row.deployed > 0 ? plain(Helpers.formatDate(row.deployed)) : unknown();
    case "uptime":
        return online ? plain(Status.uptime(row.uptime)) : unknown();
    case "nixpkgs":
        return online ? nixpkgsCell(row) : unknown();
    case "disk":
        return online ? plain(Status.disk(row)) : unknown();
    case "checked":
        return row.checked_at > 0 ? plain(Helpers.formatDate(row.checked_at)) : tagged(qsTr("never"), "");
    default:
        return unknown();
    }
}

// The texts a cell can show side by side, to size its column.
function texts(column, row) {
    switch (column) {
    case "node":
        return [row.name].concat(row.this_machine ? [qsTr("this machine")] : []);
    case "tags":
        return row.tags || [];
    case "online":
        return [Status.reachText(row.reach) || qsTr("not checked yet")].concat(row.checking === true ? [qsTr("checking…")] : []);
    case "state":
        return Status.stateTexts(row);
    default:
        return [cell(column, row).text];
    }
}

function compareKeys(left, right) {
    if (typeof left === "number" && typeof right === "number")
        return left - right;
    return String(left).localeCompare(String(right));
}

// Rows without a key go last in both directions. Equal keys keep the order of the names.
function sorted(rows, column, descending) {
    return rows.slice().sort((left, right) => {
        const a = (left.sort || {})[column] ?? null;
        const b = (right.sort || {})[column] ?? null;
        if (a === null || b === null) {
            if (a === b)
                return left.name.localeCompare(right.name);
            return a === null ? 1 : -1;
        }
        const order = compareKeys(a, b);
        if (order !== 0)
            return descending ? -order : order;
        return left.name.localeCompare(right.name);
    });
}

// The object names the tests and the self-test read a cell by.
function cellName(column) {
    const names = {
        failed: "nodeFailedCount",
        sync: "nodeSync",
        test_live: "nodeTestLive",
        reboot: "nodeReboot",
        commit: "nodeCommit",
        kernel: "nodeKernel",
        deployed: "nodeDeployed",
        uptime: "nodeUptime",
        nixpkgs: "nodeNixpkgs",
        disk: "nodeDisk",
        checked: "nodeChecked"
    };
    return names[column] || "";
}

// This machine needs no remote terminal, and a node without a target has nothing to log in to.
function canLogIn(row) {
    return (row.target || "").length > 0 && row.this_machine !== true;
}

// The action cell reserves a slot only for a button that some row shows.
function actionButtons(rows) {
    return {
        check: rows.some(row => row.checkable === true || row.checking === true),
        terminal: rows.some(canLogIn),
        rollback: rows.some(row => Boolean(row.rollback)),
        bootstrap: rows.some(row => row.bootstrappable === true)
    };
}

function actionsWidth(buttons, slot, spacing) {
    const count = [buttons.check, buttons.terminal, buttons.rollback, buttons.bootstrap].filter(Boolean).length;
    return count * slot + Math.max(0, count - 1) * spacing;
}
