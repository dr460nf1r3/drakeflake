pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls

import "../main/helpers.js" as Helpers

// Spelling and substitutions need platform text views, which Qt does not expose.
Item {
    id: fieldMenu

    required property var target
    readonly property alias selectAllAction: selectAllAction

    // The menu holds the focus while it runs an action, so a target that reports only focused edits needs this.
    signal edited

    function runEdit(change: var): void {
        const before = fieldMenu.target.text;
        change();
        if (fieldMenu.target.text !== before)
            fieldMenu.edited();
    }

    MouseArea {
        parent: fieldMenu.target
        anchors.fill: parent
        acceptedButtons: Qt.RightButton

        onClicked: menu.popup()
    }

    Controls.Menu {
        id: menu

        objectName: "fieldMenuPopup"

        Controls.Action {
            text: qsTr("Undo")
            enabled: Helpers.canEditText(fieldMenu.target, "undo")

            onTriggered: fieldMenu.runEdit(() => fieldMenu.target.undo())
        }

        Controls.Action {
            text: qsTr("Redo")
            enabled: Helpers.canEditText(fieldMenu.target, "redo")

            onTriggered: fieldMenu.runEdit(() => fieldMenu.target.redo())
        }

        Controls.MenuSeparator {
        }

        Controls.Action {
            text: qsTr("Cut")
            enabled: Helpers.canEditText(fieldMenu.target, "cut")

            onTriggered: fieldMenu.runEdit(() => fieldMenu.target.cut())
        }

        Controls.Action {
            text: qsTr("Copy")
            enabled: Helpers.canEditText(fieldMenu.target, "copy")

            onTriggered: fieldMenu.target.copy()
        }

        Controls.Action {
            text: qsTr("Paste")
            enabled: Helpers.canEditText(fieldMenu.target, "paste")

            onTriggered: fieldMenu.runEdit(() => fieldMenu.target.paste())
        }

        Controls.Action {
            id: selectAllAction

            text: qsTr("Select All")
            enabled: Helpers.canEditText(fieldMenu.target, "selectAll")

            onTriggered: fieldMenu.target.selectAll()
        }
    }
}
