pragma ComponentBehavior: Bound

import QtQuick
import Qt.labs.platform as Platform

Platform.Menu {
    id: menu

    required property var source

    title: menu.source.title

    // A type cannot name itself, and an entry is either a menu or an item, so no Instantiator can make them.
    Component.onCompleted: {
        const submenu = Qt.createComponent("GlobalSubmenu.qml");

        for (let index = 0; index < menu.source.count; index++) {
            const entry = menu.source.itemAt(index);

            if (entry.subMenu)
                menu.addMenu(submenu.createObject(menu, {
                    source: entry.subMenu
                }));
            else
                menu.addItem(itemComponent.createObject(menu, {
                    entry: entry
                }));
        }
    }

    Component {
        id: itemComponent

        Platform.MenuItem {
            id: item

            required property var entry
            readonly property var action: item.entry.action ?? null

            // A MenuSeparator has no action property at all.
            separator: item.entry.action === undefined
            text: item.action ? item.action.text : (item.entry.text ?? "")
            shortcut: item.action ? item.action.shortcut : ""
            enabled: item.action ? item.action.enabled : item.entry.enabled
            // `visible` of a closed menu's entries is always false.
            visible: item.entry.shown ?? true

            onTriggered: {
                if (item.action)
                    item.action.trigger();
            }
        }
    }
}
