pragma ComponentBehavior: Bound

import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../../components"

LabelButton {
    id: button

    property string hint: ""

    Controls.ToolTip.visible: (button.hovered || button.visualFocus) && button.hint.length > 0
    Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
    Controls.ToolTip.text: button.hint
}
