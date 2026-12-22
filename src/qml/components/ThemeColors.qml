pragma ComponentBehavior: Bound

import QtQuick

import "themecache.js" as ThemeCache

// Theme colours read from compiled files because names must map to lower case with dashes.
QtObject {
    id: colors

    property string themeName: ""
    property color background: "transparent"
    property color text: "transparent"
    property var ansi: []
    readonly property bool loaded: colors.background.a > 0

    function load(): void {
        const name = colors.themeName;

        colors.background = "transparent";
        colors.text = "transparent";
        colors.ansi = [];

        if (name.length === 0)
            return;

        ThemeCache.colors(name, found => {
            if (found === null || name !== colors.themeName)
                return;

            colors.background = found.background;
            colors.text = found.text;
            colors.ansi = found.ansi;
        });
    }

    onThemeNameChanged: colors.load()
    Component.onCompleted: colors.load()
}
