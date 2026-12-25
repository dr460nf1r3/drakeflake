.pragma library
.import "rows.js" as Rows
.import "../../main/helpers.js" as Helpers

// The value a field shows before anything is typed. A default that needs evaluation is only a hint.
function savedText(setting, info) {
    if (setting.state === "set" || setting.state === "managed")
        return setting.input;
    if (typeof info.valueInput === "string")
        return info.valueInput;
    return ["bool", "int", "enum"].includes(info.kind) && info.default ? info.default : "";
}

// What NixOS and nix-darwin refuse only while they evaluate.
function nameProblem(parent, name) {
    if (!["users.users", "home-manager.users"].includes(parent))
        return "";
    if (name.length > 31)
        return qsTr("The name of a user can have up to 31 characters.");
    return /[\s:\/]/.test(name) ? qsTr("The name of a user cannot have spaces, colons or slashes.") : "";
}

// Drafts of the entry and of the entries inside it, for one scope.
function draftsOf(drafts, entry, specialisation) {
    return Rows.draftsBelow(drafts, entry).map(key => drafts[key]).filter(draft => draft.specialisation === specialisation);
}

// `hosts` has one item for each option, empty for all hosts. An entry with several of them gets "*", which no host can be called.
function commonHost(hosts) {
    return hosts.every(host => host === hosts[0]) ? hosts[0] ?? "" : "*";
}

function visibleFields(fields, query, all) {
    const needle = query.trim().toLowerCase();

    if (needle.length > 0)
        return fields.filter(field => field.path.toLowerCase().includes(needle) || field.summary.toLowerCase().includes(needle));
    return all ? fields : fields.filter(field => field.group !== "other");
}

// `hasValue` tells whether a field name has one. A file system with a label needs no device.
function missing(fields, hasValue) {
    const labelled = fields.find(field => field.path === "label");

    return fields.filter(field => field.group === "required" && !hasValue(field.name) && !(field.path === "device" && labelled && hasValue(labelled.name)));
}

// Moves what was typed to another scope, except where that has a draft of its own.
function moveDrafts(app, entry, from, to, host) {
    for (const draft of draftsOf(app.unstagedDrafts, entry, from)) {
        const key = Helpers.changeKey("option", draft.name, to);

        if (from !== to && app.unstagedDrafts[key])
            continue;
        app.storeDraft(Helpers.changeKey("option", draft.name, from), null);
        app.storeDraft(key, Object.assign({}, draft, {
            specialisation: to,
            host: host
        }));
    }
}
