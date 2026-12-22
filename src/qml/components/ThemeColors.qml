pragma ComponentBehavior: Bound

import QtCore
import QtQuick

import "themecache.js" as ThemeCache

// Theme colours read from the theme files, since the Theme type gives QML only its name.
QtObject {
    id: colors

    property string themeName: ""
    property color background: "transparent"
    property color text: "transparent"
    property var ansi: []
    readonly property bool loaded: colors.background.a > 0

    // A theme of the user or the system profile. It is empty for the themes compiled into the library.
    function installed(name: string): url {
        const folder = "org.kde.syntax-highlighting/themes/";
        const exact = StandardPaths.locate(StandardPaths.GenericDataLocation, folder + name + ".theme");
        return exact.toString().length > 0 ? exact : StandardPaths.locate(StandardPaths.GenericDataLocation, folder + ThemeCache.fileName(name));
    }

    function load(): void {
        const name = colors.themeName;

        colors.background = "transparent";
        colors.text = "transparent";
        colors.ansi = [];

        if (name.length === 0)
            return;

        ThemeCache.colors(name, colors.installed(name).toString(), found => {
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
