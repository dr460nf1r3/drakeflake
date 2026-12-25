.pragma library
.import "../ownfiles/open.js" as OwnFiles
.import "../../main/helpers.js" as Helpers

function localFiles(locations) {
    return locations.filter(location => location.local).map(location => location.file);
}

// Why a typed value cannot go to a file of the user. Empty when it can. `place` comes from the model of the own files.
function refusal(draft, setting, info, place, target) {
    if (draft.specialisation.length > 0 || draft.host.length > 0)
        return qsTr("A value for one host or a specialisation goes to the DrakeFlake file only.");
    if (setting.state.length > 0)
        return qsTr("DrakeFlake manages this option or has a staged change for it. Remove that first.");
    if (draft.mode === "expression" || draft.priority.length > 0)
        return qsTr("A Nix expression or a priority goes to the DrakeFlake file only.");

    const own = place.fields[draft.name];

    // The form shows the merged list, which would end up in the file twice.
    const repeats = info.merges && typeof info.valueInput === "string" && info.valueInput !== (own?.input ?? "");

    if (!own)
        return repeats && (info.locations ?? []).length > 0 ? merged() : target.refusal;
    if (own.refusal.length > 0)
        return own.refusal;

    return repeats ? merged() : "";
}

function merged() {
    return qsTr("Other files add to this value. Change it on the page of the option.");
}

function write(app, entry, files, fields) {
    app.checkupModel.plan_entry("set", {
        entry: entry,
        files: files,
        fields: fields
    });
    OwnFiles.review(app);
}

function remove(app, entry, place) {
    app.checkupModel.plan_entry("remove", {
        entry: entry,
        files: place.files.map(file => file.path)
    });
    OwnFiles.review(app);
}

// What the removal means for the system. Empty when the entry is only a setting.
function removalWarning(parentName, risk, macos) {
    switch (parentName) {
    case "users.users":
        const account = macos ? qsTr("nix-darwin deletes the account only if users.knownUsers has its name. The home folder stays.") : qsTr("The next switch deletes the account. Its home folder stays.");
        return risk === "user" ? account + " " + qsTr("You are logged in as this user, and you may not be able to log in again.") : account;
    case "fileSystems":
        return risk === "mount" ? qsTr("The system needs this file system to start. Without the entry it may not boot.") : qsTr("The next boot does without this file system. The data on it stays.");
    default:
        return "";
    }
}

function noteOf(field) {
    return field.refusal.length > 0 ? (field.file.length > 0 ? field.file + ": " : "") + field.refusal : Helpers.fill(qsTr("Set in %1"), field.file);
}
