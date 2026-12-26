pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../../components"

// Only tints, so the card stays clear on a translucent window.
Rectangle {
    id: background

    required property bool selected
    required property bool hovered
    required property bool focused

    radius: Kirigami.Units.cornerRadius
    color: background.selected ? Qt.alpha(Kirigami.Theme.highlightColor, 0.2) : background.hovered ? Qt.alpha(Kirigami.Theme.highlightColor, 0.08) : Qt.alpha(Kirigami.Theme.textColor, 0.03)
    border.width: 1
    border.color: background.selected ? Kirigami.Theme.highlightColor : Qt.alpha(background.hovered ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor, background.hovered ? 0.5 : 0.15)

    FocusFrame {
        objectName: "focusFrame"
        anchors.fill: parent
        anchors.margins: -Math.round(Kirigami.Units.smallSpacing / 2)
        visible: background.focused
        border.width: 2
    }
}
