pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../main/helpers.js" as Helpers
import "status.js" as Status

// The node name and the paths come from the hive and the node, so every label is plain text.
Kirigami.Dialog {
    id: sheet

    required property var fleet
    property string node: ""
    // The record as the row showed it. The model refuses when the record changed since.
    property var record: ({})
    property string refusal: ""
    readonly property string target: sheet.record.target || ""
    readonly property bool busy: sheet.fleet.loading === true || sheet.fleet.deploying === true || (sheet.fleet.rollback || {}).running === true || (sheet.fleet.bootstrap || {}).running === true

    function show(node: string, record: var): void {
        sheet.node = node;
        sheet.record = record;
        sheet.refusal = "";
        sheet.open();
    }

    function confirm(): void {
        sheet.refusal = sheet.fleet.roll_back(sheet.node, sheet.target);
        if (sheet.refusal.length === 0)
            sheet.close();
    }

    objectName: "rollbackSheet"
    // The dialog title is not plain text, so the node name stays in a label.
    title: qsTr("Roll back")
    preferredWidth: Kirigami.Units.gridUnit * 34
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    // No button is the default, so Enter never starts a roll back.
    customFooterActions: [
        Kirigami.Action {
            objectName: "rollbackConfirm"
            text: qsTr("Roll back")
            icon.name: "edit-undo"
            enabled: sheet.target.length > 0 && !sheet.busy

            onTriggered: sheet.confirm()
        },
        Kirigami.Action {
            objectName: "rollbackCancel"
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: sheet.close()
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Controls.Label {
            objectName: "rollbackNode"
            Layout.fillWidth: true
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: qsTr("Node: %1").arg(sheet.node)
            font.bold: true
        }

        Controls.Label {
            objectName: "rollbackRecorded"
            Layout.fillWidth: true
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: qsTr("Recorded on %1, before the deploy.").arg(Helpers.formatDate(sheet.record.recorded_at || 0))
        }

        Controls.Label {
            objectName: "rollbackEarlier"
            Layout.fillWidth: true
            visible: sheet.record.earlier === true
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: qsTr("This record is from an earlier deploy. The last deploy could not read the node, so the roll back can skip the system that ran in between.")
            color: Kirigami.Theme.neutralTextColor
        }

        Controls.Label {
            Layout.fillWidth: true
            text: qsTr("System it goes back to:")
            opacity: 0.75
        }

        Controls.TextArea {
            objectName: "rollbackTarget"
            Layout.fillWidth: true
            readOnly: true
            textFormat: TextEdit.PlainText
            wrapMode: TextEdit.WrapAnywhere
            text: sheet.target
            font.family: Kirigami.Theme.fixedWidthFont.family
            Accessible.name: qsTr("System it goes back to")
        }

        Controls.Label {
            objectName: "rollbackGoal"
            Layout.fillWidth: true
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: Status.rollbackGoal(sheet.record.goal || "")
        }

        Controls.Label {
            objectName: "rollbackProblem"
            Layout.fillWidth: true
            visible: sheet.refusal.length > 0
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: sheet.refusal
            color: Kirigami.Theme.negativeTextColor
        }

        Controls.Label {
            objectName: "rollbackWarning"
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: qsTr("The roll back runs as root on the node and restarts the services that differ. Cancel stops colmena, and a node that was activating at that moment can be left half switched.")
        }
    }
}
