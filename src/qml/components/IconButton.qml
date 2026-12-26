pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../main/helpers.js" as Helpers

Controls.AbstractButton {
    id: button

    // The smallest target WCAG 2.5.8 allows.
    padding: Math.max(0, (24 - Math.max(button.icon.width, button.icon.height)) / 2)
    icon.width: Kirigami.Units.iconSizes.sizeForLabels
    icon.height: Kirigami.Units.iconSizes.sizeForLabels
    Accessible.name: button.text
    Controls.ToolTip.visible: button.hovered || button.visualFocus
    Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
    Controls.ToolTip.text: Helpers.richText(button.text)

    background: FocusFrame {
        visible: button.visualFocus
    }
    contentItem: Kirigami.Icon {
        implicitWidth: button.icon.width
        implicitHeight: button.icon.height
        source: button.icon.name || button.icon.source
        opacity: !button.enabled ? 0.55 : button.hovered || button.activeFocus ? 1.0 : 0.85
    }
}
