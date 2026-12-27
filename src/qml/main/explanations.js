.pragma library
.import "helpers.js" as Helpers

// What the head of a file has to list before the file can use it.
const ARGUMENTS = ["pkgs", "lib", "config"];

function place(location) {
    if (location.line === 0)
        return location.display;

    return Helpers.fill(qsTr("%1, line %2"), location.display, location.line);
}

function listed(places) {
    return places.map(place).join(", ");
}

function definedIn(explained) {
    return explained.places.length > 0 ? [qsTr("Set in: %1").arg(listed(explained.places))] : [];
}

function standsIn(explained) {
    return explained.places.length > 0 ? [qsTr("Place: %1").arg(listed(explained.places))] : [];
}

function refused(explained) {
    if (explained.detail.length > 0)
        return Helpers.fill(qsTr("nixpkgs refuses to build %1, because its license is not free (%2)."), explained.name, explained.detail);
    return Helpers.fill(qsTr("nixpkgs refuses to build %1, because it has known security problems: %2"), explained.name, explained.lines.join(", "));
}

function network(explained) {
    if (explained.status === 403 || explained.status === 429)
        return Helpers.fill(qsTr("%1 refused the download (HTTP %2)."), explained.name, explained.status);
    if (explained.status !== null)
        return Helpers.fill(qsTr("%1 answered the download with the error HTTP %2."), explained.name, explained.status);
    return qsTr("Nothing could be downloaded from %1.").arg(explained.name);
}

// The lines of the message, as plain text. The first one is the cause.
function describe(explained) {
    switch (explained.key) {
    case "undefined-variable":
        return [qsTr("The name %1 is not defined.").arg(explained.name)].concat(standsIn(explained), ARGUMENTS.includes(explained.name) ? qsTr("The first line of the file has to list %1 between its braces.").arg(explained.name) : qsTr("Check the spelling of the name."));
    case "syntax":
        return [qsTr("The file is no valid Nix: %1").arg(explained.detail)].concat(standsIn(explained), qsTr("What is missing often belongs at the end of the line before."));
    case "missing-attribute":
        return [explained.inPackages ? qsTr("nixpkgs has no package %1.").arg(explained.name) : qsTr("The attribute %1 does not exist.").arg(explained.name)].concat(standsIn(explained));
    case "unknown-option":
        return [qsTr("No module has the option %1.").arg(explained.name)].concat(definedIn(explained), qsTr("It was renamed or removed, it is misspelled, or its module is not imported."));
    case "wrong-type":
        return [Helpers.fill(qsTr("The value of %1 has the wrong type. Expected: %2"), explained.name, explained.detail)].concat(definedIn(explained));
    case "conflict":
        return [qsTr("%1 has two values with the same priority.").arg(explained.name)].concat(definedIn(explained), qsTr("Remove one of them, or give one a higher priority."));
    case "no-value":
        return [qsTr("%1 needs a value, and nothing sets it.").arg(explained.name)];
    case "recursion":
        return [qsTr("A value depends on itself.")].concat(standsIn(explained), explained.names.length > 0 ? qsTr("Changed since the last build that worked: %1").arg(explained.names.join(", ")) : []);
    case "assertion":
        return [qsTr("A check of your configuration failed:")].concat(explained.lines, definedIn(explained));
    case "refused":
        return [refused(explained)];
    case "broken":
        return [qsTr("nixpkgs marks %1 as broken, so it is not built.").arg(explained.name)];
    case "hash-mismatch":
        return [qsTr("The download for %1 is not the file that its hash belongs to.").arg(explained.name), qsTr("Expected: %1").arg(explained.specified), qsTr("Downloaded: %1").arg(explained.got)].concat(standsIn(explained), qsTr("After a change of the version this is normal. Otherwise the file was changed at its source, which can be an attack."));
    case "builder-failed":
        return [qsTr("%1 could not be built. Its last lines were:").arg(explained.name)];
    case "collision":
        return [Helpers.fill(qsTr("%1 and %2 contain the same file, so they cannot be installed together."), explained.names[0], explained.names[1])];
    case "disk-full":
        return [qsTr("The disk is full.")].concat(explained.freeBytes === null ? [] : qsTr("Free on the disk of the Nix store: %1").arg(Helpers.size(explained.freeBytes)));
    case "network":
        return [network(explained)].concat(explained.name.endsWith("github.com") && (explained.status === 403 || explained.status === 429) ? qsTr("GitHub allows only a few requests per hour without a login. Try again in an hour.") : []);
    case "unit-failed":
        return [qsTr("The new system runs, but these units did not start: %1").arg(explained.names.join(", "))];
    case "untracked":
        return [qsTr("Git does not track %1, so Nix does not see it.").arg(explained.name)];
    case "unknown":
        return [qsTr("Nix stopped with this message:")];
    default:
        return [];
    }
}

// What stands below the message in its original words.
function quoted(explained) {
    return ["unknown", "builder-failed", "collision"].includes(explained.key) ? explained.lines.join("\n") : "";
}
