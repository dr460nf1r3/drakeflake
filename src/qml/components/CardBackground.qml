pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

// Not Kirigami's card background, whose inner items stay solid on a translucent window.
Kirigami.ShadowedRectangle {
    id: background

    property bool hovered: false
    property bool pressed: false
    readonly property var window: background.Controls.ApplicationWindow.window
    readonly property bool clear: background.window?.vibrancy === true
    readonly property color baseColor: background.clear ? Qt.alpha(Kirigami.Theme.textColor, 0.07) : Kirigami.Theme.backgroundColor

    color: background.pressed ? Kirigami.ColorUtils.tintWithAlpha(background.baseColor, Kirigami.Theme.highlightColor, 0.3) : background.hovered ? Kirigami.ColorUtils.tintWithAlpha(background.baseColor, Kirigami.Theme.highlightColor, 0.1) : background.baseColor
    radius: Kirigami.Units.cornerRadius
    border.width: 1
    border.color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, Kirigami.Theme.frameContrast)

    shadow {
        size: background.clear ? 0 : Kirigami.Units.gridUnit
        color: Qt.rgba(0, 0, 0, 0.05)
        yOffset: 2
    }
}
