pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "configured"
import "options"
import "../main/helpers.js" as Helpers
import "entries/open.js" as Entries

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var configured: page.app.configuredModel
    readonly property var changes: page.app.changeModel
    readonly property var system: page.app.systemModel

    function focusSearch(): void {
        configuredSearch.forceActiveFocus();
    }

    title: qsTr("Options")

    actions: [
        ReloadAction {
            system: page.system
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy

        OptionViews {
            Layout.fillWidth: true
            app: page.app
            current: "configured"
        }

        DebouncedSearchField {
            id: configuredSearch

            Layout.fillWidth: true
            placeholderText: qsTr("Search configured options")
            text: page.app.configuredQuery

            onQueryEdited: query => page.app.configuredQuery = query
            onQueryCommitted: query => page.configured.search(query)
        }

        Controls.Label {
            Layout.fillWidth: true
            objectName: "configuredCount"
            visible: page.configured.values_ready
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            textFormat: Text.PlainText
            text: {
                if (page.app.configuredQuery.trim().length > 0)
                    return Helpers.matchingOptions(page.configured.total);
                if (page.configured.total === 1)
                    return qsTr("1 option set by your configuration on %1").arg(page.system.host);
                return qsTr("%1 options set by your configuration on %2").arg(Helpers.count(page.configured.total)).arg(page.system.host);
            }
        }
    }

    ListView {
        id: list

        model: page.configured
        currentIndex: -1
        reuseItems: true

        delegate: ConfiguredRow {
            id: row

            changes: page.changes

            onOpened: name => {
                list.currentIndex = row.index;
                page.app.showOption(name);
            }
            onEntriesRequested: name => Entries.showEntries(page.app, page.app.optionModel, name, page)
        }
        footer: ShowMoreFooter {
            shown: list.count
            source: page.configured
        }

        Keys.onTabPressed: event => Helpers.tabIntoOption(event, page.app.pageStack)
        Keys.onReturnPressed: (list.currentItem as Controls.ItemDelegate)?.clicked()
        Keys.onEnterPressed: (list.currentItem as Controls.ItemDelegate)?.clicked()

        ClearSelection {
            view: list
            role: "name"
        }

        NoSystemMessage {
            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            app: page.app
        }

        LoadingMessage {
            objectName: "configuredPlaceholder"
            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            visible: list.count === 0 && page.system.target_error.length === 0
            busy: !page.configured.values_ready && page.configured.values_error.length === 0
            icon.name: busy ? "" : page.configured.values_error.length > 0 ? "data-error" : "view-list-details"
            text: {
                if (page.configured.values_error.length > 0)
                    return qsTr("Could not evaluate your configuration");
                return busy ? qsTr("Evaluating your configuration…") : qsTr("No matching options");
            }
            explanation: {
                if (page.configured.values_error.length > 0)
                    return Helpers.richText(page.configured.values_error);
                return busy ? qsTr("Reading every option your host sets. The first run can take several minutes. Afterwards it is cached.") : qsTr("Try fewer or different words.");
            }

            helpfulAction: Kirigami.Action {
                enabled: page.configured.values_ready && page.app.configuredQuery.length > 0
                text: qsTr("Clear Search")
                icon.name: "edit-clear"

                onTriggered: configuredSearch.clearSearch()
            }

            LoadExplanation {
                id: explanation

                Layout.fillWidth: true
                visible: page.configured.values_error.length > 0 && explanation.explained !== null
                app: page.app
            }
        }
    }
}
