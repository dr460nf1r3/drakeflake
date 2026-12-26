pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls

import "helpers.js" as Helpers

Controls.MenuBar {
    id: appMenu

    required property var app
    required property bool generations
    readonly property var focused: appMenu.app.activeFocusItem
    readonly property bool menuOpen: Array.from(appMenu.menus).some(menu => menu.visible)
    // An open menu takes the focus, but Edit still means the field that had it.
    property var focusItem: null
    readonly property alias aboutAction: aboutAction
    readonly property alias fullscreenAction: fullscreenAction
    readonly property alias findAction: findAction
    readonly property alias backAction: viewMenu.backAction
    readonly property alias saveAction: saveAction
    readonly property alias helpAction: helpAction
    readonly property alias targetAction: targetAction
    property bool hiddenForShot: false
    readonly property bool exported: appMenu.app.settingsModel.global_menu === true
    // The only reference to the parentless global menu.
    property var globalMenu: null

    function editText(name: string): void {
        const target = appMenu.focusItem;

        if (!Helpers.canEditText(target, name))
            return;

        // Fields report only the edits made while they have the focus.
        target.forceActiveFocus(Qt.MenuBarFocusReason);
        target[name]();
    }

    function followFocus(): void {
        if (!appMenu.menuOpen && !(appMenu.focused instanceof Controls.MenuBarItem))
            appMenu.focusItem = appMenu.focused;
    }

    // Without a parent its shortcuts match no window, so each key fires only this bar's action.
    function mirror(): var {
        const component = Qt.createComponent("GlobalMenu.qml");
        const mirrored = component.createObject(null, {
            source: appMenu,
            window: appMenu.app
        });
        if (mirrored === null)
            console.warn("global menu failed: " + component.errorString());
        return mirrored;
    }

    // Once the window exists, which the global menu attaches to. The registrar probe answers after startup.
    function syncGlobalMenu(): void {
        if (!appMenu.exported) {
            if (appMenu.globalMenu !== null) {
                appMenu.globalMenu.destroy();
                appMenu.globalMenu = null;
            }
            return;
        }

        if (appMenu.globalMenu === null)
            Qt.callLater(() => {
                if (appMenu.exported && appMenu.globalMenu === null)
                    appMenu.globalMenu = appMenu.mirror();
            });
    }

    visible: !appMenu.exported && !appMenu.hiddenForShot

    onExportedChanged: appMenu.syncGlobalMenu()
    onFocusedChanged: appMenu.followFocus()
    onMenuOpenChanged: appMenu.followFocus()
    Component.onCompleted: {
        appMenu.followFocus();
        appMenu.syncGlobalMenu();
    }

    KeyMenu {
        title: qsTr("File")

        Controls.Action {
            id: saveAction

            text: qsTr("Save Changes")
            shortcut: StandardKey.Save
            enabled: appMenu.app.changeModel.count > 0

            onTriggered: Helpers.applyPrimary(appMenu.app)
        }

        Controls.Action {
            id: targetAction

            text: qsTr("Switch Target…")
            shortcut: Helpers.targetPickerShortcut()
            enabled: !!appMenu.app.targetsModel && !appMenu.app.setupOpen

            onTriggered: appMenu.app.globalDrawer.openTargets()
        }

        Controls.Action {
            text: qsTr("Quit DrakeFlake")
            shortcut: StandardKey.Quit

            onTriggered: appMenu.app.close()
        }
    }

    KeyMenu {
        title: qsTr("Edit")

        Controls.Action {
            text: qsTr("Undo")
            shortcut: StandardKey.Undo
            enabled: Helpers.canEditText(appMenu.focusItem, "undo")

            onTriggered: appMenu.editText("undo")
        }

        Controls.Action {
            text: qsTr("Redo")
            shortcut: StandardKey.Redo
            enabled: Helpers.canEditText(appMenu.focusItem, "redo")

            onTriggered: appMenu.editText("redo")
        }

        Controls.MenuSeparator {
        }

        Controls.Action {
            text: qsTr("Cut")
            // Breeze logs a warning for a standard key with more than one binding.
            shortcut: "Ctrl+X"
            enabled: Helpers.canEditText(appMenu.focusItem, "cut")

            onTriggered: appMenu.editText("cut")
        }

        Controls.Action {
            text: qsTr("Copy")
            shortcut: "Ctrl+C"
            enabled: Helpers.canEditText(appMenu.focusItem, "copy")

            onTriggered: appMenu.editText("copy")
        }

        Controls.Action {
            text: qsTr("Paste")
            shortcut: "Ctrl+V"
            enabled: Helpers.canEditText(appMenu.focusItem, "paste")

            onTriggered: appMenu.editText("paste")
        }

        Controls.Action {
            text: qsTr("Select All")
            shortcut: StandardKey.SelectAll
            enabled: Helpers.canEditText(appMenu.focusItem, "selectAll")

            onTriggered: appMenu.editText("selectAll")
        }

        Controls.Action {
            id: findAction

            text: qsTr("Find in Page")
            shortcut: StandardKey.Find
            enabled: typeof appMenu.app.pageStack.currentItem?.focusSearch === "function"

            onTriggered: Helpers.focusSearch(appMenu.app.pageStack.currentItem)
        }

        Controls.MenuSeparator {
        }

        Controls.Action {
            text: qsTr("Settings…")
            shortcut: StandardKey.Preferences

            onTriggered: appMenu.app.showSection("settings")
        }
    }

    ViewMenu {
        id: viewMenu

        app: appMenu.app
        generations: appMenu.generations
    }

    KeyMenu {
        title: qsTr("Window")

        Controls.Action {
            text: qsTr("Minimize")
            shortcut: "Ctrl+M"

            onTriggered: appMenu.app.showMinimized()
        }

        Controls.Action {
            id: fullscreenAction

            text: qsTr("Toggle Full Screen")
            shortcut: appMenu.app.macos ? "Ctrl+Meta+F" : "F11"

            onTriggered: appMenu.app.toggleFullScreen()
        }
    }

    KeyMenu {
        title: qsTr("Help")

        Controls.Action {
            id: helpAction

            text: qsTr("Help for This Page")
            shortcut: StandardKey.HelpContents

            onTriggered: appMenu.app.showHelp(appMenu.app.section)
        }

        Controls.Action {
            text: qsTr("DrakeFlake Handbook")

            onTriggered: appMenu.app.showHelp("docs")
        }

        Controls.Action {
            id: aboutAction

            objectName: "menuAboutAction"
            text: qsTr("About DrakeFlake")

            onTriggered: appMenu.app.showSection("about")
        }
    }
}
