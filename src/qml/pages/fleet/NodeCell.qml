pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

// The text comes from the node, so it is plain text.
Item {
    id: cell

    // { text, tone, known } from columns.js. An empty tone shows plain text, any other a tag.
    property var value: ({
            text: "",
            tone: "",
            known: false
        })
    readonly property string text: cell.value.known ? cell.value.text : ""
    readonly property bool tagged: cell.value.known && cell.value.tone.length > 0

    implicitHeight: Math.max(tag.implicitHeight, label.implicitHeight)
    Accessible.role: Accessible.Cell
    Accessible.name: cell.value.known ? cell.value.text : qsTr("unknown")

    Tag {
        id: tag

        anchors.verticalCenter: parent.verticalCenter
        visible: cell.tagged
        text: cell.value.text
        tone: cell.value.tone || "neutral"
    }

    Controls.Label {
        id: label

        visible: !cell.tagged
        textFormat: Text.PlainText
        elide: Text.ElideRight
        text: cell.value.text
        opacity: cell.value.known ? 1 : 0.5
        Controls.ToolTip.visible: hover.hovered && label.truncated
        Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
        Controls.ToolTip.text: Helpers.richText(label.text)

        anchors {
            left: parent.left
            right: parent.right
            verticalCenter: parent.verticalCenter
        }

        HoverHandler {
            id: hover
        }
    }
}
