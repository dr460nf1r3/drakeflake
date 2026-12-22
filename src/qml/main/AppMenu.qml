pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls

import "helpers.js" as Helpers
import "sections.js" as Sections

Controls.MenuBar {
    id: appMenu

    required property var app
    required property bool generations
    readonly property var focusItem: appMenu.app.activeFocusItem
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

    function editText(name: string): void {
        if (Helpers.canEditText(appMenu.focusItem, name))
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
    Component.onCompleted: appMenu.syncGlobalMenu()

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
            shortcut: StandardKey.Cut
            enabled: Helpers.canEditText(appMenu.focusItem, "cut")

            onTriggered: appMenu.editText("cut")
        }

        Controls.Action {
            text: qsTr("Copy")
            shortcut: StandardKey.Copy
            enabled: Helpers.canEditText(appMenu.focusItem, "copy")

            onTriggered: appMenu.editText("copy")
        }

        Controls.Action {
            text: qsTr("Paste")
            shortcut: StandardKey.Paste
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

    Controls.Menu {
        title: qsTr("View")

        Controls.Action {
            text: Sections.title("overview")
            shortcut: Sections.shortcut("overview")

            onTriggered: appMenu.app.showSection("overview")
        }

        Controls.Action {
            text: Sections.title("options")
            shortcut: Sections.shortcut("options")

            onTriggered: appMenu.app.showSection("options")
        }

        Controls.Action {
            text: Sections.title("home")
            shortcut: Sections.shortcut("home")

            onTriggered: appMenu.app.showSection("home")
        }

        Controls.Action {
            text: Sections.title("packages")
            shortcut: Sections.shortcut("packages")

            onTriggered: appMenu.app.showSection("packages")
        }

        Controls.Action {
            text: Sections.title("functions")
            shortcut: Sections.shortcut("functions")

            onTriggered: appMenu.app.showSection("functions")
        }

        Controls.MenuItem {
            id: generationsItem

            readonly property bool shown: appMenu.generations

            action: viewGenerations
            visible: generationsItem.shown

            Controls.Action {
                id: viewGenerations

                text: Sections.title("generations")
                shortcut: Sections.shortcut("generations")

                onTriggered: appMenu.app.showSection("generations")
            }
        }

        Controls.Action {
            text: Sections.title("actions")
            shortcut: Sections.shortcut("actions")

            onTriggered: appMenu.app.showSection("actions")
        }

        Controls.Action {
            text: Sections.title("cleanup")
            shortcut: Sections.shortcut("cleanup")

            onTriggered: appMenu.app.showSection("cleanup")
        }

        Controls.Action {
            text: Sections.title("installed")

            onTriggered: appMenu.app.showSection("installed")
        }

        Controls.Action {
            text: Sections.title("vulnerabilities")

            onTriggered: appMenu.app.showSection("vulnerabilities")
        }

        Controls.Action {
            text: Sections.title("inputs")
            shortcut: Sections.shortcut("inputs")

            onTriggered: appMenu.app.showSection("inputs")
        }

        Controls.Action {
            text: Sections.title("upgrade")

            onTriggered: appMenu.app.showSection("upgrade")
        }

        Controls.Action {
            text: Sections.title("pulls")

            onTriggered: appMenu.app.showSection("pulls")
        }

        Controls.MenuItem {
            id: impermanenceItem

            readonly property bool shown: Sections.offered("impermanence", appMenu.app.macos)

            action: viewImpermanence
            visible: impermanenceItem.shown

            Controls.Action {
                text: Sections.title("secrets")

                onTriggered: appMenu.app.showSection("secrets")
            }

            Controls.Action {
                id: viewImpermanence

                text: Sections.title("impermanence")

                onTriggered: appMenu.app.showSection("impermanence")
            }
        }

        Controls.Action {
            id: backAction

            text: qsTr("Back")
            shortcut: "Ctrl+["
            enabled: appMenu.app.pageStack.depth > 1

            onTriggered: Helpers.goBack(appMenu.app.pageStack)
        }

        Controls.MenuSeparator {
        }

        Controls.Action {
            text: Sections.title("tree")

            onTriggered: appMenu.app.showSection("tree")
        }

        Controls.Action {
            text: Sections.title("changes")

            onTriggered: appMenu.app.showSection("changes")
        }

        Controls.Action {
            text: Sections.title("configured")

            onTriggered: appMenu.app.showSection("configured")
        }

        Controls.Action {
            text: Sections.title("history")

            onTriggered: appMenu.app.showSection("history")
        }

        Controls.Action {
            text: Sections.title("log")

            onTriggered: appMenu.app.showSection("log")
        }

        Controls.Action {
            text: Sections.title("settings")

            onTriggered: appMenu.app.showSection("settings")
        }

        Controls.Action {
            text: Sections.title("about")

            onTriggered: appMenu.app.showSection("about")
        }
    }

    Controls.Menu {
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
