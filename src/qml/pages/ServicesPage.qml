pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "entries/open.js" as Entries
import "services"
import "services/states.js" as States

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var units: page.app.unitsModel
    readonly property alias actionDialog: dialog
    property string query: ""
    property bool showAll: false

    function focusSearch(): void {
        searchField.forceActiveFocus();
    }

    // Enter on a button inside the row arrives here too.
    function toggleCurrent(): void {
        const row = list.currentItem as Controls.ItemDelegate;

        if (row?.activeFocus)
            row.clicked();
    }

    function request(action: string): void {
        if (States.asksFirst(action, page.units.opened))
            dialog.ask(action, page.units.opened);
        else
            page.run(action);
    }

    // The question for a password and what systemctl says are on the Console.
    function run(action: string): void {
        page.units.act(action);
        page.app.showSection("log");
    }

    title: qsTr("Services")

    actions: [
        Kirigami.Action {
            objectName: "reloadUnits"
            text: qsTr("Refresh")
            icon.name: "view-refresh"
            displayHint: Kirigami.DisplayHint.IconOnly
            tooltip: qsTr("Ask systemd for the services again")

            onTriggered: page.units.load()
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy

        DebouncedSearchField {
            id: searchField

            objectName: "unitSearch"
            Layout.fillWidth: true
            placeholderText: qsTr("Search services and what they do")

            onQueryCommitted: query => page.query = query
        }

        Controls.CheckBox {
            objectName: "allUnits"
            text: qsTr("Also show units that are not in your configuration, mounts and other kinds")
            checked: page.showAll

            onToggled: page.showAll = checked
        }

        Kirigami.InlineMessage {
            objectName: "unitsElsewhere"
            Layout.fillWidth: true
            visible: !page.units.here
            type: Kirigami.MessageType.Information
            text: qsTr("This host is another computer, so the list shows its services without their state.")
        }

        ErrorMessage {
            objectName: "unitsError"
            Layout.fillWidth: true
            problem: page.units.error
        }

        Kirigami.InlineMessage {
            objectName: "definitionsError"
            Layout.fillWidth: true
            visible: page.units.definitions_error.length > 0
            type: Kirigami.MessageType.Warning
            text: qsTr("The services of your configuration could not be read, so the list shows every service: %1").arg(Helpers.richText(page.units.definitions_error))
        }
    }

    onQueryChanged: page.units.filter(page.query, page.showAll)
    onShowAllChanged: page.units.filter(page.query, page.showAll)

    PageLoad {
        owner: page
        // The state is that of this computer, but another target defines other services.
        basis: page.app.systemModel.target_ready ? "ready" : ""
        running: page.app.systemModel.running

        onLoad: page.units.load()
    }

    Timer {
        objectName: "unitTimer"
        interval: 3000
        repeat: true
        running: page.visible && page.units.here

        onTriggered: page.units.look_again()
    }

    ListView {
        id: list

        objectName: "unitList"
        model: page.units
        currentIndex: -1

        delegate: UnitRow {
            id: row

            app: page.app

            onClicked: {
                if (row.open)
                    page.units.close();
                else
                    page.units.open(row.key);
            }
            onActionRequested: action => page.request(action)
            onOptionRequested: name => Helpers.showOptionOf(page.app, name)
            onDefinitionRequested: (name, parentName) => Entries.showEntry(page.app, name.startsWith("home-manager.") ? page.app.homeModel : page.app.optionModel, name, parentName, page, false)
        }

        Keys.onReturnPressed: page.toggleCurrent()
        Keys.onEnterPressed: page.toggleCurrent()

        ClearSelection {
            view: list
        }

        LoadingMessage {
            objectName: "unitsPlaceholder"
            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            visible: list.count === 0 && (page.units.loading || page.units.error.length === 0)
            busy: page.units.loading
            icon.name: page.units.loading ? "" : "view-process-system"
            text: page.units.loading ? qsTr("Asking systemd…") : qsTr("No matches")
        }
    }

    ActionDialog {
        id: dialog

        onConfirmed: action => page.run(action)
    }
}
