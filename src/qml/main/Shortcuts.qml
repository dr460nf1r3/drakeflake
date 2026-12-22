pragma ComponentBehavior: Bound

import QtQuick

import "helpers.js" as Helpers

Item {
    id: shortcuts

    required property var app

    Shortcut {
        sequence: "Escape"

        onActivated: Helpers.goBack(shortcuts.app.pageStack)
    }
}
