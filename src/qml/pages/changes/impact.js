.pragma library
.import "../../main/helpers.js" as Helpers
.import "../fleet/checks.js" as Checks

// Tones are those of `Checks.line`.

function list(tone, text, names) {
    return (names || []).length > 0 ? [Checks.line(tone, text.arg(names.join(", ")))] : [];
}

function findingLine(finding) {
    if (finding.kind === "missing_source")
        return Checks.line("negative", Helpers.fill(qsTr("The container %1 mounts %2, which does not exist."), finding.container, finding.path));

    return Checks.findingLine(finding);
}

function firewallLines(firewall) {
    if (!firewall)
        return [];

    switch (firewall.state) {
    case "on":
        return [Checks.line("neutral", qsTr("The firewall is turned on."))];
    case "off":
        return [Checks.line("negative", qsTr("The firewall is turned off."))];
    default:
        return list("neutral", qsTr("The firewall opens: %1"), firewall.opened).concat(list("neutral", qsTr("The firewall closes: %1"), firewall.closed));
    }
}

function problems(impact) {
    const findings = impact.findings.map(findingLine);
    const session = list("negative", qsTr("Ends the graphical session: %1"), impact.session);
    const connection = list("neutral", qsTr("Can cut the network connection: %1"), impact.units.connection);
    const containers = list("neutral", qsTr("Containers that go down: %1"), impact.units.containers);
    const users = list("negative", qsTr("Users that are removed: %1"), impact.removed_users);

    return findings.concat(session, connection, containers, firewallLines(impact.firewall), users);
}

function units(impact) {
    return Checks.unitLines(Object.assign({}, impact.units, {
        connection: [],
        containers: []
    }));
}

function growth(before, after) {
    return after >= before ? qsTr("+%1").arg(Helpers.size(after - before)) : qsTr("−%1").arg(Helpers.size(before - after));
}

function versions(list) {
    return list.filter(version => version.length > 0).join(", ") || qsTr("no version");
}

function packageText(entry) {
    if (entry.old.length === 0)
        return Helpers.fill(qsTr("%1, new, %2"), versions(entry.new), growth(entry.old_size, entry.new_size));

    if (entry.new.length === 0)
        return Helpers.fill(qsTr("%1, removed, %2"), versions(entry.old), growth(entry.old_size, entry.new_size));

    return Helpers.fill(qsTr("%1 → %2, %3"), versions(entry.old), versions(entry.new), growth(entry.old_size, entry.new_size));
}

function settingText(setting) {
    if (setting.after === null)
        return qsTr("The new value is not known.");

    if (setting.same)
        return qsTr("Stays %1. Another definition wins, or it already had this value.").arg(setting.after);

    return setting.before === null ? setting.after : Helpers.fill(qsTr("%1 → %2"), setting.before, setting.after);
}
