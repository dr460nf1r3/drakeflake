pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "helpers.js" as Helpers

Controls.ToolButton {
    id: button

    required property var targets
    required property var system
    readonly property bool overridden: button.targets.targets.some(target => target.active && !Helpers.isLoadedTarget(target, button.system))
    readonly property string shownName: button.overridden ? button.system.host || button.system.flake : button.targets.active
    // Only one of the buttons may own the keys, or Qt calls them ambiguous.
    property bool shortcuts: false
    readonly property alias menu: targetMenu

    signal chosen(string name)
    signal manageRequested

    // A single "&" marks the key of a control and is not shown.
    function literal(name: string): string {
        return name.replace(/&/g, "&&");
    }

    function open(): void {
        targetMenu.popup(button, 0, button.height);
    }

    objectName: "targetButton"
    icon.name: "arrow-down"
    // The arrow follows the name, as in the other dropdowns.
    LayoutMirroring.enabled: true
    LayoutMirroring.childrenInherit: false
    text: button.literal(button.shownName)
    Accessible.name: qsTr("Target: %1").arg(button.shownName)
    Accessible.role: Accessible.ButtonMenu
    Controls.ToolTip.visible: (button.hovered || button.visualFocus) && !targetMenu.visible
    Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
    Controls.ToolTip.text: Helpers.richText(qsTr("Target: %1 (%2)").arg(button.shownName).arg(Helpers.targetPickerShortcut()))

    onClicked: button.open()

    KeyMenu {
        id: targetMenu

        // A refused switch leaves the mark on the entry that was clicked.
        onAboutToShow: {
            for (let index = 0; index < entries.count; index++) {
                const entry = entries.objectAt(index) as Controls.MenuItem;
                entry.checked = Helpers.isLoadedTarget(button.targets.targets[index], button.system);
            }
        }

        Instantiator {
            id: entries

            model: button.targets.targets

            delegate: Controls.MenuItem {
                id: entry

                required property var modelData
                required property int index

                objectName: "targetEntry"
                autoExclusive: true

                action: Controls.Action {
                    text: button.literal(entry.modelData.name)
                    checkable: true
                    checked: Helpers.isLoadedTarget(entry.modelData, button.system)
                    shortcut: button.shortcuts ? Helpers.targetShortcut(entry.index) : ""

                    onTriggered: button.chosen(entry.modelData.name)
                }
            }

            onObjectAdded: (index, object) => targetMenu.insertItem(index, object)
            onObjectRemoved: (index, object) => targetMenu.removeItem(object)
        }

        Controls.MenuSeparator {
        }

        Controls.MenuItem {
            objectName: "targetConfigure"
            text: qsTr("Configure Targets")
            icon.name: "configure"

            onTriggered: button.manageRequested()
        }
    }
}
