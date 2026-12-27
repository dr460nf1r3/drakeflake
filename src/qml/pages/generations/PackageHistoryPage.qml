pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Kirigami.ScrollablePage {
    id: page

    required property var app
    property string query: ""
    readonly property var generations: page.app.generationsModel
    readonly property bool loading: page.generations.timeline_loading
    readonly property var found: {
        void page.loading;
        return page.generations.package_history(page.query);
    }

    function focusSearch(): void {
        searchField.forceActiveFocus();
    }

    title: qsTr("Find a Package")

    actions: [
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy

        DebouncedSearchField {
            id: searchField

            objectName: "packageHistorySearch"
            Layout.fillWidth: true
            placeholderText: qsTr("Package name, for example firefox")

            onQueryCommitted: query => page.query = query
        }

        Controls.Label {
            objectName: "packageHistorySummary"
            Layout.fillWidth: true
            visible: page.found.matches > page.found.rows.length
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            wrapMode: Text.Wrap
            text: qsTr("%1 packages match, the first %2 are listed.").arg(page.found.matches).arg(page.found.rows.length)
        }

        InlineMessage {
            objectName: "packageHistoryError"
            Layout.fillWidth: true
            visible: page.generations.timeline_error.length > 0
            type: Kirigami.MessageType.Error
            text: Helpers.richText(page.generations.timeline_error)
        }
    }

    Component.onCompleted: {
        page.generations.load_timeline();
        Qt.callLater(page.focusSearch);
    }

    ListView {
        id: list

        objectName: "packageHistoryList"
        model: page.found.rows
        currentIndex: -1

        delegate: PackageHistoryRow {
        }

        LoadingMessage {
            objectName: "packageHistoryHint"
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count === 0 && (page.loading || page.generations.timeline_error.length === 0)
            busy: page.loading
            icon.name: busy ? "" : "search"
            text: {
                if (page.loading)
                    return qsTr("Reading the packages of every generation…");

                return page.query.trim().length > 0 ? qsTr("No generation has such a package") : qsTr("Search for a package");
            }
            explanation: page.loading || page.query.trim().length > 0 ? "" : qsTr("The list shows which generation brought another version, added the package or removed it.")
        }
    }
}
