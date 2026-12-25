.pragma library
.import "../ownfiles/open.js" as OwnFiles
.import "../../main/helpers.js" as Helpers

function localFiles(locations) {
    return locations.filter(location => location.local).map(location => location.file);
}

// A draft of the form as `own_refusal` reads it.
function typed(draft, info, place, target) {
    return {
        name: draft.name,
        on: "form",
        mode: draft.mode,
        priority: draft.priority,
        host: draft.host,
        specialisation: draft.specialisation,
        merged: OwnFiles.mergedInput(info),
        own: place.fields[draft.name] ?? null,
        closed: target.refusal
    };
}

function write(app, entry, files, fields) {
    app.ownFilesModel.plan_entry("set", {
        entry: entry,
        files: files,
        fields: fields
    });
    OwnFiles.review(app);
}

function remove(app, entry, place) {
    app.ownFilesModel.plan_entry("remove", {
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
