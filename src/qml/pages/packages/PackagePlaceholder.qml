pragma ComponentBehavior: Bound

import QtQuick

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds

LoadingMessage {
    id: placeholder

    required property var packages
    required property string query
    readonly property bool failed: placeholder.packages.error.length > 0 && placeholder.packages.size === 0

    busy: !placeholder.failed && (placeholder.packages.set_loading || placeholder.packages.size === 0 || placeholder.packages.command_mode && (placeholder.packages.command_state === Kinds.commandSearching || placeholder.packages.command_state === Kinds.commandDownloading))
    icon.name: placeholder.busy ? "" : placeholder.failed ? "data-error" : "search"
    text: {
        if (placeholder.failed)
            return qsTr("Could not index packages");
        if (placeholder.packages.set_loading)
            return qsTr("Indexing %1…").arg(placeholder.packages.package_set);
        if (placeholder.packages.size === 0)
            return qsTr("Indexing packages…");
        if (placeholder.packages.command_mode) {
            if (placeholder.packages.command_state === Kinds.commandSearching)
                return qsTr("Looking up the command…");
            if (placeholder.packages.command_state === Kinds.commandDownloading)
                return qsTr("Downloading the command index…");
            return placeholder.query.length > 0 ? Helpers.richText(qsTr("No package has a program named %1").arg(placeholder.query)) : qsTr("Type a program name");
        }
        return qsTr("No matching packages");
    }
    explanation: {
        if (placeholder.failed)
            return Helpers.richText(placeholder.packages.error);
        if (placeholder.packages.set_loading)
            return qsTr("Package sets are indexed the first time you open them, then kept until your flake changes.");
        if (placeholder.packages.size === 0)
            return qsTr("Packages come from the nixpkgs your system uses. This takes a few seconds the first time.");
        if (placeholder.packages.command_mode)
            return qsTr("Programs are matched by their exact name in bin/.");
        return qsTr("Try another name or a word from the description.");
    }
}
