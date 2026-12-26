pragma ComponentBehavior: Bound

import QtQuick

import "helpers.js" as Helpers

Item {
    id: shortcuts

    required property var app

    Shortcut {
        sequence: "Escape"

        onActivated: {
            if (shortcuts.app.tour?.active === true)
                shortcuts.app.tour.skip();
            else
                Helpers.goBack(shortcuts.app.pageStack);
        }
    }
}
