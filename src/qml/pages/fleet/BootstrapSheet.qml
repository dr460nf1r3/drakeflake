pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

// The node name, the host and the disks come from the hive, so every label is plain text.
Kirigami.Dialog {
    id: sheet

    required property var fleet
    required property var setupModel
    property string node: ""
    // What `bootstrap_sheet` answered when the sheet opened.
    property var start: ({})
    property var target: ({})
    property var draft: ({})
    property var run: ({})
    property string refusal: ""
    // Whether the options differ from the ones the sheet opened with, so closing it remembers them.
    property bool edited: false
    readonly property var hiveNode: sheet.visible ? (sheet.fleet.nodes || []).find(each => each.name === sheet.node) || ({}) : ({})
    readonly property string disks: (sheet.hiveNode.disks || []).join(", ")
    // From the phase box, so the warning does not depend on a valid plan.
    readonly property bool wipes: (sheet.draft.phases || ["disko"]).includes("disko")
    readonly property var plan: {
        // Every model property shares one notify signal, so this asks again after any change of the model.
        void sheet.fleet.loading;
        return sheet.visible ? sheet.fleet.bootstrap_plan(sheet.sent()) : ({});
    }
    readonly property int unsaved: sheet.plan.unsaved || 0
    readonly property string problem: sheet.refusal.length > 0 ? sheet.refusal : sheet.plan.error || ""
    readonly property bool busy: sheet.fleet.loading === true || sheet.fleet.deploying === true || (sheet.fleet.rollback || {}).running === true || (sheet.fleet.bootstrap || {}).running === true
    readonly property bool confirmed: sheet.node.length > 0 && typedField.text === sheet.node
    readonly property bool ready: sheet.confirmed && sheet.unsaved === 0 && (sheet.plan.error || "").length === 0 && (sheet.plan.command || "").length > 0 && !sheet.busy

    // Why the changed options of a closed sheet were not saved.
    signal rememberRefused(string why)

    function show(node: string): void {
        sheet.node = node;
        sheet.start = sheet.fleet.bootstrap_sheet(node);
        sheet.target = {
            host: sheet.start.host || "",
            user: sheet.start.user || "root",
            port: sheet.start.port || 22
        };
        options.value = sheet.start.options || {};
        sheet.draft = options.value;
        paths.value = {
            hardware_path: sheet.start.hardware_path || ""
        };
        sheet.run = paths.sent();
        typedField.text = "";
        sheet.refusal = "";
        sheet.edited = false;
        sheet.open();
    }

    function sent(): var {
        return {
            node: sheet.node,
            target: sheet.target,
            options: sheet.draft,
            run: sheet.run
        };
    }

    function setTarget(key: string, value: var): void {
        const next = Object.assign({}, sheet.target);
        next[key] = value;
        sheet.target = next;
        sheet.refusal = "";
    }

    function confirm(): void {
        sheet.refusal = sheet.fleet.bootstrap_node(sheet.sent(), typedField.text);
        if (sheet.refusal.length === 0) {
            // A started bootstrap has remembered the options already.
            sheet.edited = false;
            sheet.close();
        }
    }

    objectName: "bootstrapSheet"
    title: qsTr("Install NixOS")
    preferredWidth: Kirigami.Units.gridUnit * 42
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    // No button is the default, so Enter in a field never starts an install.
    customFooterActions: [
        Kirigami.Action {
            objectName: "bootstrapInstall"
            text: sheet.wipes ? qsTr("Erase Disks and Install") : qsTr("Install")
            icon.name: sheet.wipes ? "data-warning" : "run-install"
            enabled: sheet.ready

            onTriggered: sheet.confirm()
        },
        Kirigami.Action {
            objectName: "bootstrapCancel"
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: sheet.close()
        }
    ]

    // The name was typed for the disks shown before.
    onDisksChanged: typedField.text = ""
    onAboutToHide: {
        const refusal = sheet.edited ? sheet.fleet.remember_bootstrap(sheet.sent()) : "";
        sheet.edited = false;
        if (refusal.length > 0)
            sheet.rememberRefused(refusal);
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        InlineMessage {
            objectName: "bootstrapUnsaved"
            Layout.fillWidth: true
            visible: sheet.unsaved > 0
            type: Kirigami.MessageType.Warning
            text: qsTr("There are unsaved changes. nixos-anywhere installs the flake as it is on disk, so save or discard them first.")
        }

        Controls.Label {
            objectName: "bootstrapNode"
            Layout.fillWidth: true
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: qsTr("Node: %1").arg(sheet.node)
            font.bold: true
        }

        // Always shown, so the warning never waits for the plan or a show animation.
        InlineMessage {
            objectName: "bootstrapWipes"
            Layout.fillWidth: true
            visible: true
            type: sheet.wipes ? Kirigami.MessageType.Error : Kirigami.MessageType.Information
            text: Helpers.richText(sheet.wipes ? qsTr("disko partitions and formats these disks of the target. All data on them is destroyed: %1").arg(sheet.disks) : qsTr("The disko phase is off, so these disks are not partitioned or formatted: %1").arg(sheet.disks))
        }

        GridLayout {
            columns: 2
            columnSpacing: Kirigami.Units.largeSpacing
            rowSpacing: Kirigami.Units.smallSpacing

            FieldLabel {
                id: hostLabel

                Layout.minimumWidth: options.labelColumnWidth
                text: qsTr("Target host:")
            }

            RowLayout {
                spacing: Kirigami.Units.smallSpacing

                Controls.TextField {
                    id: hostField

                    objectName: "bootstrapHost"
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 12
                    text: sheet.target.host || ""
                    Accessible.name: hostLabel.text

                    onTextEdited: sheet.setTarget("host", hostField.text)
                }

                FieldLabel {
                    Layout.alignment: Qt.AlignVCenter
                    Layout.topMargin: 0
                    text: qsTr("User:")
                }

                Controls.TextField {
                    id: userField

                    objectName: "bootstrapUser"
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 6
                    text: sheet.target.user || ""
                    Accessible.name: qsTr("User on the target")

                    onTextEdited: sheet.setTarget("user", userField.text)
                }

                FieldLabel {
                    Layout.alignment: Qt.AlignVCenter
                    Layout.topMargin: 0
                    text: qsTr("Port:")
                }

                Controls.SpinBox {
                    id: portBox

                    objectName: "bootstrapPort"
                    from: 1
                    to: 65535
                    editable: true
                    value: sheet.target.port || 22
                    textFromValue: (value, locale) => String(value)
                    valueFromText: (text, locale) => parseInt(text, 10) || 22
                    Accessible.name: qsTr("SSH port of the target")

                    onValueModified: sheet.setTarget("port", portBox.value)
                }
            }

            Item {
                visible: forwardedBox.visible
            }

            CheckBox {
                id: forwardedBox

                objectName: "bootstrapForwarded"
                visible: portBox.value !== 22
                text: qsTr("The port is forwarded to the node")
                checked: sheet.target.forwarded === true
                Controls.ToolTip.visible: forwardedBox.hovered
                Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                Controls.ToolTip.text: qsTr("The installer listens on port 22. Turn this on when a router or a virtual machine passes this port on to it.")

                onToggled: sheet.setTarget("forwarded", forwardedBox.checked)
            }
        }

        BootstrapOptions {
            id: options

            Layout.fillWidth: true
            labelWidth: paths.ownLabelWidth

            onEdited: {
                sheet.refusal = "";
                sheet.edited = true;
                sheet.draft = options.value;
                sheet.run = paths.sent();
            }
        }

        BootstrapPaths {
            id: paths

            Layout.fillWidth: true
            labelWidth: options.ownLabelWidth
            setupModel: sheet.setupModel
            hardware: (sheet.draft.hardware_config || "none") !== "none"
            flake: sheet.start.flake || ""
            node: sheet.node

            onEdited: {
                sheet.refusal = "";
                sheet.edited = true;
                sheet.run = paths.sent();
            }
        }

        Controls.Label {
            Layout.fillWidth: true
            text: qsTr("Command:")
            opacity: 0.75
        }

        Controls.TextArea {
            objectName: "bootstrapCommand"
            Layout.fillWidth: true
            readOnly: true
            textFormat: TextEdit.PlainText
            wrapMode: TextEdit.WrapAnywhere
            text: sheet.plan.command || ""
            font.family: Kirigami.Theme.fixedWidthFont.family
            Accessible.name: qsTr("Command that runs")
        }

        ErrorMessage {
            objectName: "bootstrapProblem"
            Layout.fillWidth: true
            problem: sheet.problem
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Controls.Label {
                objectName: "bootstrapConfirmLabel"
                textFormat: Text.PlainText
                text: sheet.wipes ? qsTr("The disks above lose all data. Type %1 to confirm:").arg(sheet.node) : qsTr("Type %1 to confirm:").arg(sheet.node)
            }

            Controls.TextField {
                id: typedField

                objectName: "bootstrapTyped"
                Layout.fillWidth: true
                placeholderText: sheet.node
                Accessible.name: qsTr("Node name to confirm the install")
            }
        }

        Controls.Label {
            objectName: "bootstrapNote"
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: qsTr("nixos-anywhere runs in the Console, and the password bar there answers ssh. Cancel stops it, and a disk it was writing is left half written. Run the install again to finish it.")
        }
    }
}
