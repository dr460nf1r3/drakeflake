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
    readonly property bool online: details.modelData.reach === "online"
    readonly property var keys: details.modelData.keys || []
    readonly property var disks: details.modelData.disks || []
    readonly property var failedUnits: details.online ? details.modelData.failed_units || [] : []
    readonly property bool hasFailed: details.failedUnits.length > 0
    readonly property bool hasPending: Status.pendingText(details.modelData.pending).length > 0
    readonly property bool wide: content.width >= Kirigami.Units.gridUnit * 40
    readonly property var facts: [
        {
            id: "system",
            title: qsTr("System"),
            value: [details.modelData.system, details.modelData.build_on_target ? qsTr("builds on the node") : ""].filter(part => part.length > 0).join(" · ")
        },
        {
            id: "keys",
            title: qsTr("Keys"),
            value: details.keys.join(", ")
        },
        {
            id: "disks",
            title: qsTr("Disks"),
            value: details.disks.join(", ")
        }
    ]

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

        NodeValues {
            objectName: "nodeValues"
            Layout.fillWidth: true
            modelData: details.modelData
            facts: details.facts

            onTagChosen: tag => details.tagChosen(tag)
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
            Layout.topMargin: Kirigami.Units.smallSpacing
            Layout.bottomMargin: Kirigami.Units.smallSpacing
            visible: details.hasPending || details.hasFailed
        }

        GridLayout {
            Layout.fillWidth: true
            visible: details.hasPending || details.hasFailed
            columns: details.wide ? 2 : 1
            columnSpacing: Kirigami.Units.gridUnit
            rowSpacing: Kirigami.Units.largeSpacing
            uniformCellWidths: details.wide && details.hasPending && details.hasFailed

            NodePending {
                Layout.fillWidth: true
                Layout.alignment: Qt.AlignTop
                pending: details.modelData.pending
            }

            NodeFailedUnits {
                objectName: "nodeFailedUnits"
                Layout.fillWidth: true
                Layout.alignment: Qt.AlignTop
                visible: details.hasFailed
                units: details.failedUnits
                reading: details.log.node === details.modelData.name && details.log.running === true

                onLogRequested: unit => details.logRequested(unit)
            }
        }

        NodeRemote {
            Layout.fillWidth: true
            modelData: details.modelData
            log: details.log
            refusal: details.refusal

            onLogRequested: unit => details.logRequested(unit)
        }
    }
}
