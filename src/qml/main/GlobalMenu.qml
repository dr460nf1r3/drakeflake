pragma ComponentBehavior: Bound

import QtQuick
import Qt.labs.platform as Platform

Platform.MenuBar {
    id: bar

    required property var source

    Instantiator {
        model: bar.source.menus

        delegate: GlobalSubmenu {
            required property var modelData

            source: modelData
        }

        onObjectAdded: (index, object) => bar.insertMenu(index, object)
        onObjectRemoved: (index, object) => bar.removeMenu(object)
    }
}
