pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: checks

    required property var fleetModel
    readonly property var fleet: checks.fleetModel.settings
    readonly property string flake: checks.fleet.flake || ""
    readonly property var folders: checks.fleet.tray_checks || []
    readonly property var others: checks.folders.filter(folder => folder !== checks.flake)
    readonly property bool trayRuns: checks.fleet.status_refresh === "app_tray"
    property string error: ""

    function store(folder: string, on: bool): void {
        checks.error = checks.fleetModel.set_tray_checks(folder, on);
    }

    Layout.fillWidth: true
    spacing: Kirigami.Units.smallSpacing

    Controls.CheckBox {
        id: loadedBox

        objectName: "fleetTrayChecks"
        enabled: checks.flake.length > 0
        checked: checks.flake.length > 0 && checks.folders.includes(checks.flake)
        text: qsTr("Check the loaded hive from the tray")

        onToggled: checks.store(checks.flake, loadedBox.checked)
    }

    Controls.Label {
        objectName: "fleetTrayChecksHint"
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        textFormat: Text.PlainText
        text: checks.flake.length === 0 ? qsTr("Read a hive on the Fleet page to turn this on.") : !checks.trayRuns ? qsTr("The tray checks only while status checks are set to run while DrakeFlake or the tray runs.") : qsTr("The tray notifies you when a node goes offline, falls out of sync, has failed units or no longer evaluates.")
    }

    Repeater {
        model: checks.others

        delegate: RowLayout {
            id: otherRow

            required property string modelData
            required property int index

            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Controls.Label {
                objectName: "fleetTrayFolder_" + otherRow.index
                Layout.fillWidth: true
                elide: Text.ElideMiddle
                textFormat: Text.PlainText
                text: otherRow.modelData
            }

            IconButton {
                objectName: "fleetTrayRemove_" + otherRow.index
                text: qsTr("Stop checking this hive from the tray")
                icon.name: "list-remove"

                onClicked: checks.store(otherRow.modelData, false)
            }
        }
    }

    Controls.Label {
        objectName: "fleetTrayChecksError"
        Layout.fillWidth: true
        visible: checks.error.length > 0
        text: checks.error
        textFormat: Text.PlainText
        color: Kirigami.Theme.negativeTextColor
        wrapMode: Text.Wrap
    }
}
