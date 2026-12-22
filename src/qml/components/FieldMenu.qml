pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls

import "../main/helpers.js" as Helpers

// Spelling and substitutions need platform text views, which Qt does not expose.
Item {
    id: fieldMenu

    required property var target
    readonly property alias selectAllAction: selectAllAction

    MouseArea {
        parent: fieldMenu.target
        anchors.fill: parent
        acceptedButtons: Qt.RightButton

        onClicked: menu.popup()
    }

    Controls.Menu {
        id: menu

        Controls.Action {
            text: qsTr("Undo")
            enabled: Helpers.canEditText(fieldMenu.target, "undo")

            onTriggered: fieldMenu.target.undo()
        }

        Controls.Action {
            text: qsTr("Redo")
            enabled: Helpers.canEditText(fieldMenu.target, "redo")

            onTriggered: fieldMenu.target.redo()
        }

        Controls.MenuSeparator {
        }

        Controls.Action {
            text: qsTr("Cut")
            enabled: Helpers.canEditText(fieldMenu.target, "cut")

            onTriggered: fieldMenu.target.cut()
        }

        Controls.Action {
            text: qsTr("Copy")
            enabled: Helpers.canEditText(fieldMenu.target, "copy")

            onTriggered: fieldMenu.target.copy()
        }

        Controls.Action {
            text: qsTr("Paste")
            enabled: Helpers.canEditText(fieldMenu.target, "paste")

            onTriggered: fieldMenu.target.paste()
        }

        Controls.Action {
            id: selectAllAction

            text: qsTr("Select All")
            enabled: Helpers.canEditText(fieldMenu.target, "selectAll")

            onTriggered: fieldMenu.target.selectAll()
        }
    }
}
