pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls

import "helpers.js" as Helpers

KeyMenu {
    id: editMenu

    required property var app
    required property var focusItem
    readonly property alias findAction: findAction

    function editText(name: string): void {
        const target = editMenu.focusItem;

        if (!Helpers.canEditText(target, name))
            return;

        // Fields report only the edits made while they have the focus.
        target.forceActiveFocus(Qt.MenuBarFocusReason);
        target[name]();
    }

    title: qsTr("Edit")

    Controls.Action {
        text: qsTr("Undo")
        shortcut: StandardKey.Undo
        enabled: Helpers.canEditText(editMenu.focusItem, "undo")

        onTriggered: editMenu.editText("undo")
    }

    Controls.Action {
        text: qsTr("Redo")
        shortcut: StandardKey.Redo
        enabled: Helpers.canEditText(editMenu.focusItem, "redo")

        onTriggered: editMenu.editText("redo")
    }

    Controls.MenuSeparator {
    }

    Controls.Action {
        text: qsTr("Cut")
        // Breeze logs a warning for a standard key with more than one binding.
        shortcut: "Ctrl+X"
        enabled: Helpers.canEditText(editMenu.focusItem, "cut")

        onTriggered: editMenu.editText("cut")
    }

    Controls.Action {
        text: qsTr("Copy")
        shortcut: "Ctrl+C"
        enabled: Helpers.canEditText(editMenu.focusItem, "copy")

        onTriggered: editMenu.editText("copy")
    }

    Controls.Action {
        text: qsTr("Paste")
        shortcut: "Ctrl+V"
        enabled: Helpers.canEditText(editMenu.focusItem, "paste")

        onTriggered: editMenu.editText("paste")
    }

    Controls.Action {
        text: qsTr("Select All")
        shortcut: StandardKey.SelectAll
        enabled: Helpers.canEditText(editMenu.focusItem, "selectAll")

        onTriggered: editMenu.editText("selectAll")
    }

    Controls.Action {
        id: findAction

        text: qsTr("Find in Page")
        shortcut: StandardKey.Find
        enabled: typeof editMenu.app.pageStack.currentItem?.focusSearch === "function"

        onTriggered: Helpers.focusSearch(editMenu.app.pageStack.currentItem)
    }

    Controls.MenuSeparator {
    }

    Controls.Action {
        text: qsTr("Settings…")
        shortcut: StandardKey.Preferences

        onTriggered: editMenu.app.showSection("settings")
    }
}
