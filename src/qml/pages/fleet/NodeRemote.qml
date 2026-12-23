pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

// Unit names and log lines come from the node, so they stay plain text.
ColumnLayout {
    id: remote

    required property var modelData
    // The fleet model's `log`. It belongs to this node only when its node matches.
    property var log: ({})
    // Why the last log or terminal of this node did not start.
    property string refusal: ""
    readonly property bool online: remote.modelData.reach === "online"
    readonly property var failedUnits: remote.online ? (remote.modelData.failed_units || []) : []
    readonly property bool ownLog: remote.log.node === remote.modelData.name

    signal logRequested(string unit)

    function logProblem(log: var): string {
        switch (log.error) {
        case "":
        case undefined:
            return "";
        case "no_access":
            return qsTr("The login user may not read the system journal of this node. Add it to the group systemd-journal.");
        case "unreachable":
            return qsTr("colmena could not reach the node over SSH.");
        default:
            return (log.message || "").length > 0 ? log.message : qsTr("The log could not be read.");
        }
    }

    spacing: Kirigami.Units.smallSpacing

    Flow {
        Layout.fillWidth: true
        visible: remote.failedUnits.length > 0
        spacing: Kirigami.Units.smallSpacing

        Repeater {
            model: remote.failedUnits

            // A Breeze button that is a delegate itself logs a TypeError when the list changes.
            delegate: Row {
                id: failedUnit

                required property string modelData

                Controls.Button {
                    objectName: "nodeShowLog_" + failedUnit.modelData
                    text: qsTr("Show Log of %1").arg(failedUnit.modelData)
                    icon.name: "text-x-log"
                    enabled: !(remote.ownLog && remote.log.running === true)

                    onClicked: remote.logRequested(failedUnit.modelData)
                }
            }
        }
    }

    Controls.Label {
        objectName: "nodeRemoteRefusal"
        Layout.fillWidth: true
        visible: remote.refusal.length > 0
        textFormat: Text.PlainText
        text: remote.refusal
        color: Kirigami.Theme.negativeTextColor
        wrapMode: Text.Wrap
    }

    RowLayout {
        Layout.fillWidth: true
        visible: remote.ownLog
        spacing: Kirigami.Units.smallSpacing

        Controls.Label {
            Layout.fillWidth: true
            textFormat: Text.PlainText
            text: remote.log.running === true ? qsTr("Reading the log of %1…").arg(remote.log.unit || "") : qsTr("Log of %1").arg(remote.log.unit || "")
            font.bold: true
            elide: Text.ElideRight
        }

        Controls.ToolButton {
            objectName: "nodeLogCopy"
            enabled: (remote.log.text || "").length > 0
            text: qsTr("Copy")
            icon.name: "edit-copy"

            onClicked: clipboard.copyText(remote.log.text)
        }

        Controls.ToolButton {
            objectName: "nodeLogReload"
            enabled: remote.log.running !== true
            text: qsTr("Refresh")
            icon.name: "view-refresh"

            onClicked: remote.logRequested(remote.log.unit)
        }
    }

    Controls.Label {
        objectName: "nodeLogProblem"
        Layout.fillWidth: true
        visible: remote.ownLog && text.length > 0
        textFormat: Text.PlainText
        text: remote.ownLog ? remote.logProblem(remote.log) : ""
        color: Kirigami.Theme.negativeTextColor
        wrapMode: Text.Wrap
    }

    Controls.Label {
        objectName: "nodeLogCut"
        Layout.fillWidth: true
        visible: remote.ownLog && remote.log.cut === true
        text: qsTr("The log was cut at 256 KiB.")
        color: Kirigami.Theme.neutralTextColor
        wrapMode: Text.Wrap
    }

    // A long log scrolls in its own area, so the rows below stay near.
    Controls.ScrollView {
        id: logView

        Layout.fillWidth: true
        Layout.preferredHeight: Math.min(logBlock.implicitHeight, Kirigami.Units.gridUnit * 20)
        visible: remote.ownLog && (remote.log.text || "").length > 0
        contentWidth: logView.availableWidth

        CodeBlock {
            id: logBlock

            objectName: "nodeLog"
            width: logView.availableWidth
            highlightNix: false
            text: remote.ownLog ? (remote.log.text || "") : ""
        }
    }

    Clipboard {
        id: clipboard
    }
}
