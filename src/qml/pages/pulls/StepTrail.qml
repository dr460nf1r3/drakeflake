pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../../main/helpers.js" as Helpers
import "status.js" as Status

Flow {
    id: trail

    required property var steps
    readonly property int next: trail.steps.findIndex(entry => !entry.reached)

    spacing: Kirigami.Units.smallSpacing

    Repeater {
        model: trail.steps

        delegate: Row {
            id: stop

            required property var modelData
            required property int index
            readonly property bool reached: stop.modelData.reached
            readonly property string label: Status.stepLabel(stop.modelData)

            objectName: "pullStep"
            spacing: Kirigami.Units.smallSpacing
            Accessible.role: Accessible.StaticText
            Accessible.name: stop.reached ? qsTr("%1, reached").arg(stop.label) : qsTr("%1, not reached").arg(stop.label)
            Controls.ToolTip.visible: hover.hovered && stop.modelData.at > 0
            Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
            Controls.ToolTip.text: stop.reached ? qsTr("Seen on %1").arg(Helpers.formatDate(stop.modelData.at)) : qsTr("Not there on %1").arg(Helpers.formatDate(stop.modelData.at))

            HoverHandler {
                id: hover
            }

            Rectangle {
                anchors.verticalCenter: parent.verticalCenter
                visible: stop.index > 0
                width: Kirigami.Units.gridUnit
                height: 2
                color: stop.reached ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.disabledTextColor
            }

            Rectangle {
                objectName: "pullStepDot"
                anchors.verticalCenter: parent.verticalCenter
                width: Math.round(Kirigami.Units.gridUnit * 0.6)
                height: width
                radius: width / 2
                color: stop.reached ? Kirigami.Theme.positiveTextColor : "transparent"
                border.width: 2
                border.color: stop.reached ? Kirigami.Theme.positiveTextColor : stop.index === trail.next ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.disabledTextColor
            }

            Controls.Label {
                objectName: "pullStepLabel"
                text: stop.label
                textFormat: Text.PlainText
                opacity: stop.reached || stop.index === trail.next ? 1 : 0.75
            }
        }
    }
}
