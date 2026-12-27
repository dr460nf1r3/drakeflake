pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds

LoadingMessage {
    id: placeholder

    required property var catalog
    required property var packages
    required property string query
    readonly property string step: placeholder.catalog.state
    readonly property bool unindexed: placeholder.step === Kinds.appsWaiting && placeholder.packages.error.length > 0
    readonly property bool downloadable: !placeholder.catalog.downloading && (placeholder.step === Kinds.appsAbsent || placeholder.step === Kinds.appsFailed)
    readonly property bool failed: placeholder.unindexed || placeholder.downloadable && placeholder.catalog.error.length > 0
    readonly property bool unmatched: placeholder.step === Kinds.appsReady && !placeholder.catalog.downloading && placeholder.query.length > 0

    signal allPackagesRequested

    busy: placeholder.catalog.downloading || placeholder.step === Kinds.appsLoading || placeholder.step === Kinds.appsWaiting && !placeholder.unindexed
    icon.name: placeholder.busy ? "" : placeholder.failed ? "data-error" : placeholder.downloadable ? "download" : "search"
    text: {
        if (placeholder.catalog.downloading)
            return qsTr("Downloading the list of apps…");
        if (placeholder.unindexed)
            return qsTr("Could not index packages");
        if (placeholder.step === Kinds.appsWaiting)
            return qsTr("Indexing packages…");
        if (placeholder.step === Kinds.appsLoading)
            return qsTr("Reading the list of apps…");
        if (placeholder.failed)
            return qsTr("Could not get the list of apps");
        return placeholder.downloadable ? qsTr("Browse apps with icons and descriptions") : qsTr("No matching apps");
    }
    explanation: {
        if (placeholder.unindexed)
            return Helpers.richText(placeholder.packages.error);
        if (placeholder.failed)
            return Helpers.richText(placeholder.catalog.error);
        if (placeholder.unmatched)
            return qsTr("Only programs with a window are listed here. All packages also have command line tools and libraries.");
        return placeholder.downloadable ? qsTr("nixpkgs has no such list, so it comes from the drakeflake-appstream project on GitHub, which reads the desktop and AppStream files of the packages from the binary cache. The download is about 19 MB and stays on this computer.") : "";
    }

    helpfulAction: Kirigami.Action {
        enabled: placeholder.downloadable || placeholder.unmatched
        text: placeholder.unmatched ? qsTr("Search All Packages") : qsTr("Download")
        icon.name: placeholder.unmatched ? "search" : "download"

        onTriggered: {
            if (placeholder.unmatched)
                placeholder.allPackagesRequested();
            else
                placeholder.catalog.download();
        }
    }
}
