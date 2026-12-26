pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "status.js" as Status

// Node text, so plain text.
Row {
    id: cell

    required property var modelData
    readonly property string deployState: cell.modelData.deploy || ""
    readonly property string upkeepState: cell.modelData.upkeep || ""
    readonly property string chore: cell.modelData.upkeep_chore || ""
    readonly property string health: cell.modelData.health || ""
    readonly property string nodeState: Status.nodeState(cell.modelData)

    spacing: Kirigami.Units.smallSpacing
    clip: true

    Controls.Label {
        id: broken

        objectName: "nodeBroken"
        anchors.verticalCenter: parent.verticalCenter
        width: Math.min(broken.implicitWidth, cell.width)
        visible: cell.modelData.broken === true
        textFormat: Text.PlainText
        elide: Text.ElideRight
        text: Status.brokenText(cell.modelData)
        color: Kirigami.Theme.negativeTextColor
        Controls.ToolTip.visible: brokenHover.hovered && (cell.modelData.error || "").length > 0
        Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
        Controls.ToolTip.text: Helpers.richText(cell.modelData.error || "")

        HoverHandler {
            id: brokenHover
        }
    }

    Tag {
        objectName: "nodeDeploy"
        anchors.verticalCenter: parent.verticalCenter
        visible: cell.deployState.length > 0
        text: Status.deployText(cell.deployState, cell.modelData.deploy_goal || "")
        tone: Status.deployTone(cell.deployState)
    }

    Tag {
        objectName: "nodeUpkeep"
        anchors.verticalCenter: parent.verticalCenter
        visible: cell.upkeepState.length > 0
        text: Status.upkeepText(cell.chore, cell.upkeepState, cell.modelData.upkeep_detail || "")
        tone: Status.deployTone(cell.upkeepState)
    }

    Tag {
        objectName: "nodeHealth"
        anchors.verticalCenter: parent.verticalCenter
        // Two tags of this length do not fit, and the details show the health too.
        visible: cell.health.length > 0 && cell.upkeepState.length === 0
        text: Status.healthText(cell.health)
        tone: cell.health === "healthy" ? "positive" : "negative"
    }

    Tag {
        objectName: "nodeState"
        anchors.verticalCenter: parent.verticalCenter
        visible: cell.nodeState.length > 0
        text: cell.nodeState
        tone: Status.stateTone(cell.nodeState)
    }

    Controls.Label {
        anchors.verticalCenter: parent.verticalCenter
        visible: cell.modelData.broken !== true && cell.deployState.length === 0 && cell.upkeepState.length === 0 && cell.health.length === 0 && cell.nodeState.length === 0
        text: "—"
        opacity: 0.75
        Accessible.name: qsTr("unknown")
    }
}
