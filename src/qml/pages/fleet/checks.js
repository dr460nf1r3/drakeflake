.pragma library
.import "../../main/helpers.js" as Helpers

// The checks of a review as lines, the most important ones first. Tones are "negative",
// "neutral" and "" for plain text.

function line(tone, text) {
    return {
        tone: tone,
        text: text
    };
}

function findingLine(finding) {
    switch (finding.kind) {
    case "store_full":
        return line("negative", qsTr("The new system does not fit: it needs %1, and /nix has %2 free.").arg(Helpers.size(finding.need)).arg(Helpers.size(finding.free)));
    case "store_tight":
        return line("neutral", qsTr("The new system leaves little space: it needs %1, and /nix has %2 free.").arg(Helpers.size(finding.need)).arg(Helpers.size(finding.free)));
    case "boot_full":
        return line("negative", qsTr("The new kernel does not fit: it needs %1, and /boot has %2 free.").arg(Helpers.size(finding.need)).arg(Helpers.size(finding.free)));
    case "reboot":
        return line("", qsTr("The new kernel runs only after a reboot."));
    case "missing_source":
        return line("negative", qsTr("The container %1 mounts %2, which does not exist on the node.").arg(finding.container).arg(finding.path));
    default:
        return line("", finding.kind);
    }
}

function unitLines(units) {
    switch (units.state) {
    case "no_room":
        return [line("", qsTr("Units: not checked, because the system does not fit."))];
    case "other_failed":
        return [line("neutral", qsTr("Units: not checked, because the dry activation of another node failed."))];
    case "failed":
        return [line("negative", qsTr("Units: the dry activation failed. %1").arg(units.detail || ""))];
    case "changes":
        break;
    default:
        return [];
    }

    const lists = [["neutral", units.connection, qsTr("Can cut your connection: %1")], ["neutral", units.containers, qsTr("Containers that go down: %1")], ["", units.stop, qsTr("Stops: %1")], ["", units.restart, qsTr("Restarts: %1")], ["", units.reload, qsTr("Reloads: %1")], ["", units.start, qsTr("Starts: %1")], ["neutral", units.kept, qsTr("Changed, but keeps running as it is: %1")]];
    const shown = lists.filter(([, names]) => (names || []).length > 0).map(([tone, names, text]) => line(tone, text.arg(names.join(", "))));

    return shown.length > 0 ? shown : [line("", qsTr("No unit stops or restarts."))];
}

function lines(checks) {
    if (!checks)
        return [];
    return (checks.findings || []).map(findingLine).concat(unitLines(checks.units || {}));
}
