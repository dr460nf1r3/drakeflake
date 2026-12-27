pragma ComponentBehavior: Bound

import QtQuick

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds

LoadingMessage {
    id: placeholder

    required property var packages
    required property string query
    required property bool onlyInstalled
    readonly property string problem: placeholder.packages.set_error.length > 0 ? placeholder.packages.set_error : placeholder.packages.size === 0 ? placeholder.packages.error : ""
    readonly property bool failed: placeholder.problem.length > 0

    function notFound(): string {
        const set = placeholder.packages.package_set;

        if (set.length > 0)
            return (placeholder.onlyInstalled ? qsTr("No installed package in %1 has a program named %2") : qsTr("No package in %1 has a program named %2")).arg(set).arg(placeholder.query);

        return (placeholder.onlyInstalled ? qsTr("No installed package has a program named %1") : qsTr("No package has a program named %1")).arg(placeholder.query);
    }

    busy: !placeholder.failed && (placeholder.packages.set_loading || placeholder.packages.size === 0 || placeholder.packages.command_mode && (placeholder.packages.command_state === Kinds.commandSearching || placeholder.packages.command_state === Kinds.commandDownloading))
    icon.name: placeholder.busy ? "" : placeholder.failed ? "data-error" : "search"
    text: {
        if (placeholder.failed)
            return placeholder.packages.package_set.length > 0 ? qsTr("Could not index %1").arg(placeholder.packages.package_set) : qsTr("Could not index packages");
        if (placeholder.packages.set_loading)
            return qsTr("Indexing %1…").arg(placeholder.packages.package_set);
        if (placeholder.packages.size === 0)
            return qsTr("Indexing packages…");
        if (placeholder.packages.command_mode) {
            if (placeholder.packages.command_state === Kinds.commandSearching)
                return qsTr("Looking up the command…");
            if (placeholder.packages.command_state === Kinds.commandDownloading)
                return qsTr("Downloading the command index…");
            if (placeholder.packages.command_state === Kinds.commandMissingIndex)
                return qsTr("The command index is not downloaded yet");
            if (placeholder.packages.command_state === Kinds.commandError)
                return qsTr("Could not look up the command");
            return placeholder.query.length > 0 ? Helpers.richText(placeholder.notFound()) : qsTr("Type a program name");
        }
        return qsTr("No matching packages");
    }
    explanation: {
        if (placeholder.failed)
            return Helpers.richText(placeholder.problem);
        if (placeholder.packages.set_loading)
            return qsTr("Package sets are indexed the first time you open them, then kept until your flake changes.");
        if (placeholder.packages.size === 0)
            return qsTr("Packages come from the nixpkgs your system uses. The first time takes up to a few minutes.");
        if (placeholder.packages.command_mode)
            return qsTr("Programs are matched by their exact name in bin/.");
        return qsTr("Try another name or a word from the description.");
    }
}
