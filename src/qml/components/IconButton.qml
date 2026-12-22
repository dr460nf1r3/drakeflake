pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../main/helpers.js" as Helpers

Controls.AbstractButton {
    id: button

    padding: 0
    icon.width: Kirigami.Units.iconSizes.sizeForLabels
    icon.height: Kirigami.Units.iconSizes.sizeForLabels
    Accessible.name: button.text
    Controls.ToolTip.visible: button.hovered
    Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
    Controls.ToolTip.text: Helpers.richText(button.text)

    background: Rectangle {
        color: "transparent"
        radius: Kirigami.Units.cornerRadius
        border.width: 1
        border.color: Kirigami.Theme.focusColor
        visible: button.visualFocus
    }
    contentItem: Kirigami.Icon {
        implicitWidth: button.icon.width
        implicitHeight: button.icon.height
        source: button.icon.name || button.icon.source
        opacity: !button.enabled ? 0.4 : button.hovered || button.activeFocus ? 1.0 : 0.85
    }
}
