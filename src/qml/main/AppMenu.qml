pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls

import "helpers.js" as Helpers

Controls.MenuBar {
    id: appMenu

    required property var app
    required property bool generations
    // Hardcoded "Ctrl+" sequences would need the physical control key on a Mac.
    readonly property string mod: appMenu.app.macos ? "Meta" : "Ctrl"
    readonly property var focusItem: appMenu.app ? appMenu.app.activeFocusItem : null
    readonly property alias aboutAction: aboutAction
    readonly property alias fullscreenAction: fullscreenAction
    readonly property alias findAction: findAction
    readonly property alias backAction: backAction
    readonly property alias saveAction: saveAction
    readonly property alias helpAction: helpAction
    property bool hiddenForShot: false
    readonly property bool exported: appMenu.app.settingsModel.global_menu === true
    // The only reference to the parentless global menu.
    property var globalMenu: null

    function canEdit(name: string): bool {
        return appMenu.focusItem !== null && typeof appMenu.focusItem[name] === "function";
    }

    function editText(name: string): void {
        if (appMenu.canEdit(name))
            appMenu.focusItem[name]();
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
    function exportWhenReady(): void {
        if (appMenu.exported && appMenu.globalMenu === null)
            Qt.callLater(() => {
                if (appMenu.globalMenu === null)
                    appMenu.globalMenu = appMenu.mirror();
            });
    }

    visible: !appMenu.exported && !appMenu.hiddenForShot

    onExportedChanged: appMenu.exportWhenReady()
    Component.onCompleted: appMenu.exportWhenReady()

    Controls.Menu {
        title: qsTr("File")

        Controls.Action {
            id: saveAction

            text: qsTr("Save Changes")
            shortcut: StandardKey.Save
            enabled: appMenu.app.changeModel.count > 0

            onTriggered: Helpers.applyPrimary(appMenu.app)
        }

        Controls.Action {
            text: qsTr("Quit DrakeFlake")
            shortcut: StandardKey.Quit

            onTriggered: appMenu.app.close()
        }
    }

    Controls.Menu {
        title: qsTr("Edit")

        Controls.Action {
            text: qsTr("Undo")
            shortcut: StandardKey.Undo
            enabled: appMenu.canEdit("undo") && appMenu.focusItem.canUndo === true

            onTriggered: appMenu.editText("undo")
        }

        Controls.Action {
            text: qsTr("Redo")
            shortcut: StandardKey.Redo
            enabled: appMenu.canEdit("redo") && appMenu.focusItem.canRedo === true

            onTriggered: appMenu.editText("redo")
        }

        Controls.MenuSeparator {
        }

        Controls.Action {
            text: qsTr("Cut")
            shortcut: StandardKey.Cut
            enabled: appMenu.canEdit("cut") && appMenu.focusItem.readOnly !== true && appMenu.focusItem.selectedText !== ""

            onTriggered: appMenu.editText("cut")
        }

        Controls.Action {
            text: qsTr("Copy")
            shortcut: StandardKey.Copy
            enabled: appMenu.canEdit("copy") && appMenu.focusItem.selectedText !== ""

            onTriggered: appMenu.editText("copy")
        }

        Controls.Action {
            text: qsTr("Paste")
            shortcut: StandardKey.Paste
            enabled: appMenu.canEdit("paste") && appMenu.focusItem.canPaste === true

            onTriggered: appMenu.editText("paste")
        }

        Controls.Action {
            text: qsTr("Select All")
            shortcut: StandardKey.SelectAll
            enabled: appMenu.canEdit("selectAll")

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

    Controls.Menu {
        title: qsTr("View")

        Controls.Action {
            text: qsTr("Overview")
            shortcut: appMenu.mod + "+1"

            onTriggered: appMenu.app.showSection("overview")
        }

        Controls.Action {
            text: qsTr("Options")
            shortcut: appMenu.mod + "+2"

            onTriggered: appMenu.app.showSection("options")
        }

        Controls.Action {
            text: qsTr("Home Manager")
            shortcut: appMenu.mod + "+3"

            onTriggered: appMenu.app.showSection("home")
        }

        Controls.Action {
            text: qsTr("Packages")
            shortcut: appMenu.mod + "+4"

            onTriggered: appMenu.app.showSection("packages")
        }

        Controls.Action {
            text: qsTr("Functions")
            shortcut: appMenu.mod + "+5"

            onTriggered: appMenu.app.showSection("functions")
        }

        Controls.MenuItem {
            id: generationsItem

            readonly property bool shown: appMenu.generations

            action: viewGenerations
            visible: generationsItem.shown

            Controls.Action {
                id: viewGenerations

                text: qsTr("Generations")
                shortcut: appMenu.mod + "+6"

                onTriggered: appMenu.app.showSection("generations")
            }
        }

        Controls.Action {
            text: qsTr("Actions")
            shortcut: appMenu.mod + "+7"

            onTriggered: appMenu.app.showSection("actions")
        }

        Controls.Action {
            text: qsTr("Cleanup")
            shortcut: appMenu.mod + "+8"

            onTriggered: appMenu.app.showSection("cleanup")
        }

        Controls.Action {
            text: qsTr("Inputs")
            shortcut: appMenu.mod + "+9"

            onTriggered: appMenu.app.showSection("inputs")
        }

        Controls.MenuItem {
            id: impermanenceItem

            readonly property bool shown: Helpers.sectionOffered("impermanence", appMenu.app.macos)

            action: viewImpermanence
            visible: impermanenceItem.shown

            Controls.Action {
                id: viewImpermanence

                text: qsTr("Impermanence")

                onTriggered: appMenu.app.showSection("impermanence")
            }
        }

        Controls.Action {
            id: backAction

            text: qsTr("Back")
            shortcut: appMenu.mod + "+["
            enabled: appMenu.app.pageStack.depth > 1

            onTriggered: Helpers.goBack(appMenu.app.pageStack)
        }

        Controls.MenuSeparator {
        }

        Controls.Action {
            text: qsTr("Tree View")

            onTriggered: appMenu.app.showSection("tree")
        }

        Controls.Action {
            text: qsTr("Changes")

            onTriggered: appMenu.app.showSection("changes")
        }

        Controls.Action {
            text: qsTr("Configured")

            onTriggered: appMenu.app.showSection("configured")
        }

        Controls.Action {
            text: qsTr("History")

            onTriggered: appMenu.app.showSection("history")
        }

        Controls.Action {
            text: qsTr("Console")

            onTriggered: appMenu.app.showSection("log")
        }

        Controls.Action {
            text: qsTr("Settings")

            onTriggered: appMenu.app.showSection("settings")
        }

        Controls.Action {
            text: qsTr("About")

            onTriggered: appMenu.app.showSection("about")
        }
    }

    Controls.Menu {
        title: qsTr("Window")

        Controls.Action {
            text: qsTr("Minimize")
            shortcut: appMenu.mod + "+M"

            onTriggered: appMenu.app.showMinimized()
        }

        Controls.Action {
            id: fullscreenAction

            text: qsTr("Toggle Full Screen")
            shortcut: appMenu.app.macos ? "Ctrl+Meta+F" : "F11"

            onTriggered: appMenu.app.toggleFullScreen()
        }
    }

    Controls.Menu {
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
