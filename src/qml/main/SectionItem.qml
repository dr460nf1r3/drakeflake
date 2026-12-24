pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls

import "sections.js" as Sections

Controls.MenuItem {
    id: item

    required property var app
    required property string section
    property bool shown: true

    height: item.shown ? item.implicitHeight : 0
    visible: item.shown

    action: Controls.Action {
        text: Sections.title(item.section)
        // An invisible entry would keep its shortcut.
        enabled: item.shown
        shortcut: Sections.shortcut(item.section)

        onTriggered: item.app.showSection(item.section)
    }
}
