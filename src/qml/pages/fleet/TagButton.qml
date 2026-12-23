pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../../components"

// A tag of a node that filters the table on a click.
Controls.AbstractButton {
    id: button

    padding: 0
    Accessible.name: qsTr("Show only nodes tagged %1").arg(button.text)
    Controls.ToolTip.text: qsTr("Show only nodes with this tag")
    Controls.ToolTip.visible: button.hovered || button.visualFocus
    Controls.ToolTip.delay: Kirigami.Units.toolTipDelay

    background: FocusFrame {
        z: 1
        visible: button.visualFocus
    }
    contentItem: Tag {
        text: button.text
    }
}
