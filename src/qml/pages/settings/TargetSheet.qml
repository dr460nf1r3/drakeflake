pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

Kirigami.Dialog {
    id: sheet

    required property var targets
    required property var setupModel
    required property string defaultFlake
    // Empty while a new target is added.
    property string editing: ""
    property bool loaded: false
    property string error: ""
    // A typed name stays when the flake changes.
    property bool named: false
    readonly property bool ready: nameField.text.trim().length > 0 && flakeField.text.trim().length > 0

    function showNew(): void {
        sheet.fill("", {
            name: "",
            flake: "",
            host: "",
            managed: "",
            active: false
        });
        flakeField.forceActiveFocus();
    }

    function showTarget(target: var): void {
        sheet.fill(target.name, target);
        nameField.forceActiveFocus();
    }

    function fill(editing: string, target: var): void {
        sheet.editing = editing;
        sheet.loaded = target.active;
        sheet.named = editing !== "";
        sheet.error = "";
        nameField.text = target.name;
        flakeField.text = target.flake;
        hostField.text = target.host;
        outputField.text = target.managed;
        sheet.open();
    }

    function setFlake(path: string): void {
        flakeField.text = path;
        sheet.suggestName();
    }

    function suggestName(): void {
        if (!sheet.named)
            nameField.text = flakeField.text.trim().length > 0 ? sheet.targets.suggest_name(flakeField.text) : "";
    }

    function submit(): void {
        if (!sheet.ready)
            return;

        const fields = {
            name: nameField.text,
            flake: flakeField.text,
            host: hostField.text,
            managed: outputField.text
        };
        sheet.error = sheet.editing === "" ? sheet.targets.add(fields) : sheet.targets.edit(sheet.editing, fields);

        if (sheet.error === "")
            sheet.close();
    }

    objectName: "targetSheet"
    title: sheet.editing === "" ? qsTr("Add a Target") : qsTr("Edit %1").arg(sheet.editing)
    preferredWidth: Kirigami.Units.gridUnit * 34
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    customFooterActions: [
        Kirigami.Action {
            objectName: "targetConfirm"
            text: sheet.editing === "" ? qsTr("Add") : qsTr("Save")
            icon.name: sheet.editing === "" ? "list-add" : "document-save"
            enabled: sheet.ready

            onTriggered: sheet.submit()
        },
        Kirigami.Action {
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: sheet.close()
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        GridLayout {
            Layout.fillWidth: true
            columns: 2
            columnSpacing: Kirigami.Units.largeSpacing
            rowSpacing: Kirigami.Units.smallSpacing

            FieldLabel {
                text: qsTr("System flake:")
            }

            RowLayout {
                Controls.TextField {
                    id: flakeField

                    objectName: "targetFlake"
                    Layout.fillWidth: true
                    enabled: !sheet.loaded
                    placeholderText: sheet.defaultFlake
                    font.family: Kirigami.Theme.fixedWidthFont.family
                    Accessible.name: qsTr("System flake")

                    onTextEdited: sheet.suggestName()
                    onAccepted: sheet.submit()
                }

                LabelButton {
                    id: browseButton

                    icon.name: "document-open-folder"
                    text: qsTr("Browse…")
                    display: Controls.AbstractButton.IconOnly
                    enabled: !sheet.loaded
                    Controls.ToolTip.visible: browseButton.hovered || browseButton.visualFocus
                    Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                    Controls.ToolTip.text: qsTr("Choose the folder containing flake.nix")

                    onClicked: flakePicker.open()
                }
            }

            FieldLabel {
                text: qsTr("Name:")
            }

            Controls.TextField {
                id: nameField

                objectName: "targetName"
                Layout.fillWidth: true
                maximumLength: 40
                Accessible.name: qsTr("Name")

                onTextEdited: sheet.named = nameField.text.trim().length > 0
                onAccepted: sheet.submit()
            }

            FieldLabel {
                text: qsTr("Host:")
            }

            Controls.TextField {
                id: hostField

                objectName: "targetHost"
                Layout.fillWidth: true
                enabled: !sheet.loaded
                placeholderText: qsTr("Found when the flake is loaded")
                Accessible.name: qsTr("Host")

                onAccepted: sheet.submit()
            }

            FieldLabel {
                text: qsTr("Output file:")
            }

            Controls.TextField {
                id: outputField

                objectName: "targetOutput"
                Layout.fillWidth: true
                enabled: !sheet.loaded
                placeholderText: qsTr("drakeflake.nix next to flake.nix")
                font.family: Kirigami.Theme.fixedWidthFont.family
                Accessible.name: qsTr("Output file")

                onAccepted: sheet.submit()
            }
        }

        Controls.Label {
            objectName: "targetLoadedHint"
            Layout.fillWidth: true
            visible: sheet.loaded
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: qsTr("This target is loaded. Change its flake, host and output file under Flake and Host.")
        }

        ErrorMessage {
            objectName: "targetError"
            Layout.fillWidth: true
            problem: sheet.error
        }

        PortalPicker {
            id: flakePicker

            setupModel: sheet.setupModel
            purpose: "target-flake"
            title: qsTr("Choose a System Flake")
            startFolder: flakeField.text.trim()

            onPicked: path => sheet.setFlake(path)
        }
    }
}
