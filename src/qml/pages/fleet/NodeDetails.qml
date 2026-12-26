pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "status.js" as Status

// Every text here comes from the hive or the node, so each label is plain text.
Item {
    id: details

    required property var modelData
    property var log: ({})
    property string refusal: ""
    property real indent: Kirigami.Units.gridUnit * 2
    // The columns of the table above, which the details leave out.
    property var shown: []
    readonly property bool online: details.modelData.reach === "online"
    readonly property var keys: details.modelData.keys || []
    readonly property var disks: details.modelData.disks || []
    readonly property var failedUnits: details.modelData.failed_units || []
    readonly property string facts: {
        const parts = [details.modelData.system];
        if (details.modelData.build_on_target)
            parts.push(qsTr("builds on the node"));
        return parts.filter(part => part.length > 0).join(" · ");
    }

    signal helpRequested(string anchor)
    signal logRequested(string unit)
    signal tagChosen(string tag)

    implicitHeight: content.implicitHeight + Kirigami.Units.largeSpacing * 2

    Rectangle {
        anchors.fill: parent
        color: Kirigami.Theme.alternateBackgroundColor
    }

    ColumnLayout {
        id: content

        x: details.indent
        y: Kirigami.Units.largeSpacing
        width: Math.min(details.width - content.x - Kirigami.Units.largeSpacing, Kirigami.Units.gridUnit * 60)
        spacing: Kirigami.Units.smallSpacing

        Controls.Label {
            objectName: "nodeError"
            Layout.fillWidth: true
            visible: details.modelData.broken === true
            textFormat: Text.PlainText
            text: (details.modelData.error || "").length > 0 ? details.modelData.error : qsTr("colmena cannot evaluate the deployment options of this node.")
            color: Kirigami.Theme.negativeTextColor
            font.family: Kirigami.Theme.fixedWidthFont.family
            wrapMode: Text.Wrap
        }

        Controls.Label {
            objectName: "nodeUpkeepError"
            Layout.fillWidth: true
            visible: details.modelData.upkeep === "failed"
            textFormat: Text.PlainText
            text: details.modelData.upkeep_detail || ""
            color: Kirigami.Theme.negativeTextColor
            wrapMode: Text.Wrap
        }

        Controls.Label {
            objectName: "nodeDeployError"
            Layout.fillWidth: true
            visible: (details.modelData.deploy_error || "").length > 0
            textFormat: Text.PlainText
            text: details.modelData.deploy_error || ""
            color: Kirigami.Theme.negativeTextColor
            font.family: Kirigami.Theme.fixedWidthFont.family
            wrapMode: Text.Wrap
        }

        Controls.Label {
            id: skipped

            objectName: "nodeDeploySkipped"
            Layout.fillWidth: true
            visible: skipped.text.length > 0
            text: Status.skippedText(details.modelData.deploy_skipped || "")
            wrapMode: Text.Wrap
        }

        NodeHealth {
            Layout.fillWidth: true
            modelData: details.modelData
        }

        Controls.Label {
            objectName: "nodeSyncError"
            Layout.fillWidth: true
            visible: details.modelData.in_sync === "not_evaluated" && details.modelData.broken !== true
            textFormat: Text.PlainText
            text: (details.modelData.expected_error || "").length > 0 ? details.modelData.expected_error : qsTr("colmena cannot evaluate the system of this node.")
            color: Kirigami.Theme.negativeTextColor
            font.family: Kirigami.Theme.fixedWidthFont.family
            wrapMode: Text.Wrap
        }

        NodePending {
            Layout.fillWidth: true
            pending: details.modelData.pending
        }

        Controls.Label {
            objectName: "nodeFailedUnits"
            Layout.fillWidth: true
            visible: details.online && details.failedUnits.length > 0
            textFormat: Text.PlainText
            text: qsTr("Failed units: %1").arg(details.failedUnits.join(", "))
            color: Kirigami.Theme.negativeTextColor
            wrapMode: Text.Wrap
        }

        NodeRemote {
            Layout.fillWidth: true
            modelData: details.modelData
            log: details.log
            refusal: details.refusal

            onLogRequested: unit => details.logRequested(unit)
        }

        Controls.Label {
            objectName: "nodeDetail"
            Layout.fillWidth: true
            visible: !details.online && (details.modelData.detail || "").length > 0
            textFormat: Text.PlainText
            text: details.modelData.detail || ""
            font.family: Kirigami.Theme.fixedWidthFont.family
            wrapMode: Text.Wrap
        }

        Controls.Label {
            objectName: "nodeEscalation"
            Layout.fillWidth: true
            visible: details.modelData.escalation === true
            textFormat: Text.PlainText
            text: qsTr("sudo on this node asks for a password, which colmena cannot answer.")
            color: Kirigami.Theme.neutralTextColor
            wrapMode: Text.Wrap
        }

        LabelButton {
            objectName: "nodeEscalationHelp"
            visible: details.modelData.escalation === true
            text: qsTr("Nodes with Another User")
            icon.name: "help-contents"

            onClicked: details.helpRequested("nodes-with-another-user")
        }

        Controls.Label {
            objectName: "nodeFacts"
            Layout.fillWidth: true
            visible: details.facts.length > 0
            textFormat: Text.PlainText
            text: details.facts
            wrapMode: Text.Wrap
        }

        Controls.Label {
            objectName: "nodeKeys"
            Layout.fillWidth: true
            visible: details.keys.length > 0
            textFormat: Text.PlainText
            text: qsTr("Keys: %1").arg(details.keys.join(", "))
            wrapMode: Text.Wrap
        }

        Controls.Label {
            objectName: "nodeDisks"
            Layout.fillWidth: true
            visible: details.disks.length > 0
            textFormat: Text.PlainText
            text: qsTr("Disks: %1").arg(details.disks.join(", "))
            wrapMode: Text.Wrap
        }

        Controls.Label {
            id: rollbackLine

            objectName: "nodeRollbackTarget"
            Layout.fillWidth: true
            visible: details.modelData.rollback !== null && details.modelData.rollback !== undefined
            textFormat: Text.PlainText
            text: rollbackLine.visible ? qsTr("Roll back target: %1").arg(details.modelData.rollback.target) : ""
            font.family: Kirigami.Theme.fixedWidthFont.family
            wrapMode: Text.WrapAnywhere
        }

        Kirigami.Separator {
            Layout.fillWidth: true
            visible: nodeValues.visible
        }

        NodeValues {
            id: nodeValues

            objectName: "nodeValues"
            Layout.fillWidth: true
            visible: nodeValues.any
            modelData: details.modelData
            shown: details.shown

            onTagChosen: tag => details.tagChosen(tag)
        }
    }
}
