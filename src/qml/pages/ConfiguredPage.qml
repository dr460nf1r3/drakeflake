pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "configured"
import "../main/helpers.js" as Helpers

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var configured: page.app.configuredModel
    readonly property var changes: page.app.changeModel
    readonly property var system: page.app.systemModel

    function focusSearch(): void {
        configuredSearch.forceActiveFocus();
    }

    title: qsTr("Configured")

    actions: [
        ReloadAction {
            system: page.system
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy

        DebouncedSearchField {
            id: configuredSearch

            Layout.fillWidth: true
            placeholderText: qsTr("Filter configured options…")
            text: page.app.configuredQuery

            onQueryEdited: query => page.app.configuredQuery = query
            onQueryCommitted: query => page.configured.search(query)
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.configured.values_ready
            opacity: 0.7
            font: Kirigami.Theme.smallFont
            textFormat: Text.PlainText
            text: qsTr("%1 options set by your configuration on %2").arg(Helpers.count(page.configured.total)).arg(page.system.host)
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
        }
        footer: ShowMoreFooter {
            shown: list.count
            source: page.configured
        }

        Keys.onReturnPressed: (list.currentItem as Controls.ItemDelegate)?.clicked()
        Keys.onEnterPressed: (list.currentItem as Controls.ItemDelegate)?.clicked()

        ClearSelection {
            view: list
        }

        Kirigami.PlaceholderMessage {
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count === 0
            icon.name: page.configured.values_error.length > 0 ? "data-error" : "view-list-details"
            text: {
                if (page.system.target_error.length > 0)
                    return qsTr("No system selected");
                if (page.configured.values_error.length > 0)
                    return qsTr("Could not evaluate your configuration");
                if (!page.configured.values_ready)
                    return qsTr("Evaluating your configuration…");
                return qsTr("No matching options");
            }
            explanation: {
                if (page.system.target_error.length > 0)
                    return Helpers.richText(page.system.target_error);
                if (page.configured.values_error.length > 0)
                    return Helpers.richText(page.configured.values_error);
                if (!page.configured.values_ready)
                    return qsTr("Reading every option your host sets. The first run can take several minutes. Afterwards it is cached.");
                return qsTr("Try another search.");
            }
        }
    }
}
