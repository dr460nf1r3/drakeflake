pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

// The node names come from the hive, so every label is plain text.
Kirigami.Dialog {
    id: sheet

    required property var fleet
    property string chore: "collect"
    property var nodes: []
    // Nodes whose test deploy a restart ends.
    property var testing: []
    property string refusal: ""
    readonly property bool restarting: sheet.chore === "restart"

    function show(chore: string, nodes: var): void {
        sheet.chore = chore;
        sheet.nodes = nodes.map(node => node.name);
        sheet.testing = nodes.filter(node => node.test_live === "yes").map(node => node.name);
        sheet.refusal = "";
        sheet.open();
    }

    function confirm(): void {
        sheet.refusal = sheet.fleet.maintain(sheet.nodes, sheet.chore, sheet.restarting ? atOnce.value : keepDays.value);
        if (sheet.refusal.length === 0)
            sheet.close();
    }

    objectName: "upkeepSheet"
    title: sheet.restarting ? qsTr("Restart Nodes") : qsTr("Collect Garbage")
    preferredWidth: Kirigami.Units.gridUnit * 34
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    // No button is the default, so Enter never starts anything on a node.
    customFooterActions: [
        Kirigami.Action {
            objectName: "upkeepConfirm"
            text: {
                if (sheet.restarting)
                    return sheet.nodes.length === 1 ? qsTr("Restart 1 Node") : qsTr("Restart %1 Nodes").arg(sheet.nodes.length);
                return sheet.nodes.length === 1 ? qsTr("Collect on 1 Node") : qsTr("Collect on %1 Nodes").arg(sheet.nodes.length);
            }
            icon.name: sheet.restarting ? "system-reboot" : "edit-delete"
            enabled: sheet.nodes.length > 0 && sheet.fleet.loading !== true

            onTriggered: sheet.confirm()
        },
        Kirigami.Action {
            objectName: "upkeepCancel"
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: sheet.close()
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Controls.Label {
            objectName: "upkeepNodes"
            Layout.fillWidth: true
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: {
                if (sheet.nodes.length > 0)
                    return qsTr("Nodes: %1").arg(sheet.nodes.join(", "));
                return sheet.restarting ? qsTr("No node needs a restart. Check the boxes of nodes to restart them anyway.") : qsTr("None of the checked nodes can be reached from here.");
            }
            font.bold: true
        }

        RowLayout {
            visible: !sheet.restarting
            spacing: Kirigami.Units.smallSpacing

            Controls.Label {
                text: qsTr("Keep the generations of the last days:")
            }

            Controls.SpinBox {
                id: keepDays

                objectName: "upkeepKeepDays"
                from: 1
                to: 3650
                value: 30
                editable: true
                // A click on a button does not end the editing on macOS.
                live: true
                Accessible.name: qsTr("Days of generations to keep")
            }
        }

        RowLayout {
            visible: sheet.restarting
            spacing: Kirigami.Units.smallSpacing

            Controls.Label {
                text: qsTr("Nodes to restart at once:")
            }

            Controls.SpinBox {
                id: atOnce

                objectName: "upkeepAtOnce"
                from: 1
                to: 99
                value: 1
                editable: true
                live: true
                Accessible.name: qsTr("Nodes to restart at once")
            }
        }

        Kirigami.InlineMessage {
            objectName: "upkeepTesting"
            Layout.fillWidth: true
            visible: sheet.restarting && sheet.testing.length > 0
            type: Kirigami.MessageType.Warning
            text: Helpers.richText(qsTr("A test deploy is live on %1. After the restart the boot default runs again.").arg(sheet.testing.join(", ")))
        }

        ErrorMessage {
            objectName: "upkeepProblem"
            Layout.fillWidth: true
            problem: sheet.refusal
        }

        Controls.Label {
            Layout.fillWidth: true
            Layout.preferredWidth: Kirigami.Units.gridUnit * 34
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: sheet.restarting ? qsTr("The next nodes restart only when the ones before are back and healthy. The first problem stops the rest.") : qsTr("Deletes older generations and every store path that nothing uses anymore. The running system stays. A roll back to a deleted system is no longer possible.")
        }
    }
}
