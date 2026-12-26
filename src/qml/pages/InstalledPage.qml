pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "installed"
import "installed/dependencies.js" as Dependencies
import "packages/lists.js" as Lists

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var installed: page.app.installedModel
    property string query: ""
    property string order: "freed"
    property bool several: false
    property string openPath: ""
    readonly property var found: {
        void page.installed.total_size;
        return page.installed.search(page.query, page.order, page.several);
    }

    function load(): void {
        page.installed.load();
        page.installed.load_by_hand();
    }

    function focusSearch(): void {
        searchField.forceActiveFocus();
    }

    // Enter on a button inside the row arrives here too.
    function toggleCurrent(): void {
        const row = list.currentItem as Controls.ItemDelegate;

        if (row?.activeFocus)
            row.clicked();
    }

    function searchFor(name: string): void {
        page.several = false;
        page.query = name;
        searchField.text = name;
    }

    title: qsTr("Installed")

    actions: [
        Kirigami.Action {
            objectName: "buildTimes"
            text: qsTr("Build Times")
            icon.name: "chronometer"
            tooltip: qsTr("What this machine compiled itself")
            enabled: page.installed.count > 0

            onTriggered: Helpers.push(page.app.pageStack, page.app.createPage(buildTimesPage, {}))
        },
        Kirigami.Action {
            objectName: "refreshInstalled"
            text: qsTr("Refresh")
            icon.name: "view-refresh"
            enabled: !page.installed.loading
            displayHint: Kirigami.DisplayHint.IconOnly
            tooltip: qsTr("Read what this machine runs again")

            onTriggered: page.load()
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy

        DebouncedSearchField {
            id: searchField

            objectName: "installedSearch"
            Layout.fillWidth: true
            placeholderText: qsTr("Search the running system")

            onQueryCommitted: query => page.query = query
        }

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            FilterPicker {
                id: orderBox

                objectName: "installedOrder"
                currentValue: page.order
                options: [
                    {
                        label: qsTr("Frees the most first"),
                        value: "freed"
                    },
                    {
                        label: qsTr("Largest first"),
                        value: "size"
                    },
                    {
                        label: qsTr("By name"),
                        value: "name"
                    }
                ]
                purpose: qsTr("Order")

                onPicked: value => page.order = value
            }

            Controls.CheckBox {
                objectName: "installedSeveral"
                height: orderBox.height
                text: qsTr("Only with several versions")
                checked: page.several

                onToggled: page.several = checked
            }
        }

        Kirigami.InlineMessage {
            objectName: "installedByHand"
            Layout.fillWidth: true
            visible: page.installed.by_hand.length > 0
            type: Kirigami.MessageType.Information
            text: page.installed.by_hand.length === 1 ? qsTr("1 package was installed by hand, outside of the configuration.") : qsTr("%1 packages were installed by hand, outside of the configuration.").arg(page.installed.by_hand.length)

            actions: [
                Kirigami.Action {
                    objectName: "showByHand"
                    text: qsTr("Show")
                    icon.name: "go-next"

                    onTriggered: Helpers.push(page.app.pageStack, page.app.createPage(byHandPage, {}))
                }
            ]
        }

        Controls.Label {
            objectName: "installedSummary"
            Layout.fillWidth: true
            visible: page.installed.count > 0
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: {
                const all = qsTr("%1 store paths, %2").arg(Helpers.count(page.installed.count)).arg(Helpers.size(page.installed.total_size));

                if (page.found.matches > page.found.rows.length)
                    return qsTr("%1 · %2 matches, the first %3 are listed").arg(all).arg(Helpers.count(page.found.matches)).arg(page.found.rows.length);

                return qsTr("%1 · %2").arg(all).arg(Helpers.matches(page.found.matches));
            }
        }
    }

    PageLoad {
        owner: page

        onLoad: page.load()
    }

    Component {
        id: byHandPage

        ByHandPage {
            app: page.app
        }
    }

    Component {
        id: buildTimesPage

        BuildTimesPage {
            app: page.app
        }
    }

    Clipboard {
        id: clipboard
    }

    ListView {
        id: list

        objectName: "installedList"
        model: page.found.rows
        currentIndex: -1

        delegate: InstalledRow {
            id: row

            open: page.openPath === row.modelData.path
            reasons: row.open ? page.installed.reasons(row.modelData.path) : null
            removable: {
                void page.app.packageModel.revision;
                return row.reasons !== null && Lists.isListed(page.app.packageModel, row.modelData.name, row.reasons);
            }

            onClicked: page.openPath = row.open ? "" : row.modelData.path
            onOptionRequested: name => page.app.showOption(name)
            onRemoveRequested: Lists.remove(page.app, row.modelData.name)
            onCopyRequested: clipboard.copyText(row.modelData.path)
            onDependenciesRequested: Dependencies.showPath(page.app, row.modelData.path)
        }

        Keys.onReturnPressed: page.toggleCurrent()
        Keys.onEnterPressed: page.toggleCurrent()

        ClearSelection {
            view: list
        }

        LoadingMessage {
            objectName: "installedPlaceholder"
            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            visible: list.count === 0
            busy: page.installed.count === 0 && page.installed.error.length === 0
            icon.name: page.installed.error.length > 0 ? "data-error" : page.installed.count > 0 ? "drive-harddisk" : ""
            text: {
                if (page.installed.error.length > 0)
                    return qsTr("Cannot read the running system");

                return page.installed.count > 0 ? qsTr("No matches") : qsTr("Reading the running system…");
            }
            explanation: page.installed.error.length > 0 ? Helpers.richText(page.installed.error) : ""
        }
    }
}
