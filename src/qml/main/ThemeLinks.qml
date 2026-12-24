import QtQuick
import org.kde.kirigami as Kirigami

// Kirigami's desktop style without Plasma reports Breeze Light link colours on dark schemes too.
QtObject {
    id: links

    required property bool macos
    required property var theme
    // A binding would loop (every role notifies through colorsChanged), so the link roles are set when they differ.
    property string appliedLink: ""
    property string appliedVisited: ""
    readonly property Connections watch: Connections {
        function onColorsChanged(): void {
            links.sync();
        }

        target: links.theme
    }

    function sync(): void {
        if (links.macos)
            return;
        const ours = (current, fallback, applied) => Qt.colorEqual(current, fallback) || (applied !== "" && Qt.colorEqual(current, applied));
        if (!ours(links.theme.linkColor, "#2980b9", links.appliedLink) || !ours(links.theme.visitedLinkColor, "#7f8c8d", links.appliedVisited))
            return;
        const dark = Kirigami.ColorUtils.brightnessForColor(links.theme.backgroundColor) === Kirigami.ColorUtils.Dark;
        const link = dark ? "#1d99f3" : "#2980b9";
        const visited = dark ? "#9b59b6" : "#7f8c8d";
        if (links.appliedLink !== link) {
            links.theme.linkColor = link;
            links.appliedLink = link;
        }
        if (links.appliedVisited !== visited) {
            links.theme.visitedLinkColor = visited;
            links.appliedVisited = visited;
        }
    }

    Component.onCompleted: links.sync()
}
