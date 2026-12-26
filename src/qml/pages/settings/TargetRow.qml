pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

GridLayout {
    id: row

    required property var modelData
    required property int index
    required property int count
    required property bool loaded
    property bool wide: true

    signal openRequested
    signal editRequested
    signal removeRequested
    signal moveRequested(bool up)
    signal trayToggled(bool enabled)

    function arrange(): void {
        row.wide = row.width >= Kirigami.Units.gridUnit * 28;
    }

    columns: row.wide ? 2 : 1
    columnSpacing: Kirigami.Units.smallSpacing
    rowSpacing: 0

    // A layout that changes its columns while it is arranged puts its rows on top of each other.
    onWidthChanged: Qt.callLater(row.arrange)

    ColumnLayout {
        Layout.fillWidth: true
        spacing: 0

        RowLayout {
            Controls.Label {
                objectName: "targetRowName"
                Layout.fillWidth: !stateTag.visible
                Layout.maximumWidth: row.width / 2
                textFormat: Text.PlainText
                elide: Text.ElideRight
                font.bold: row.loaded
                text: row.modelData.name
            }

            Tag {
                id: stateTag

                objectName: "targetState"
                visible: row.modelData.active
                text: row.loaded ? qsTr("loaded") : qsTr("selected, not loaded")
            }
        }

        Controls.Label {
            Layout.fillWidth: true
            textFormat: Text.PlainText
            elide: Text.ElideMiddle
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: [row.modelData.flake, row.modelData.host, Helpers.targetShortcut(row.index)].filter(part => part !== "").join(" · ")
        }
    }

    RowLayout {
        spacing: Kirigami.Units.smallSpacing

        CheckBox {
            id: trayBox

            objectName: "targetTray"
            text: qsTr("Tray checks")
            checked: row.modelData.tray
            Accessible.name: qsTr("Tray checks for %1").arg(row.modelData.name)

            onToggled: row.trayToggled(trayBox.checked)
        }

        IconButton {
            objectName: "targetOpen"
            text: qsTr("Load %1").arg(row.modelData.name)
            icon.name: "folder-open"
            enabled: !row.modelData.active

            onClicked: row.openRequested()
        }

        IconButton {
            objectName: "targetEdit"
            text: qsTr("Edit…")
            icon.name: "document-edit"

            onClicked: row.editRequested()
        }

        IconButton {
            objectName: "targetUp"
            text: qsTr("Move up")
            icon.name: "go-up"
            enabled: row.index > 0

            onClicked: row.moveRequested(true)
        }

        IconButton {
            objectName: "targetDown"
            text: qsTr("Move down")
            icon.name: "go-down"
            enabled: row.index < row.count - 1

            onClicked: row.moveRequested(false)
        }

        IconButton {
            objectName: "targetRemove"
            text: row.modelData.active ? qsTr("The selected target cannot be removed") : qsTr("Remove…")
            icon.name: "edit-delete"
            enabled: !row.modelData.active

            onClicked: row.removeRequested()
        }
    }
}
