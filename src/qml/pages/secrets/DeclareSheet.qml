pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

Kirigami.Dialog {
    id: sheet

    required property var secrets
    property var file: null
    property var keys: []
    property string user: ""
    property string owner: ""
    property string group: ""
    property var units: []
    property string problem: ""
    readonly property var host: sheet.secrets.host
    readonly property bool single: sheet.keys.length < 2
    // A home on its own has the options of a Home Manager user and no user to choose.
    readonly property bool system: sheet.user.length === 0 && sheet.host.whole_system

    function show(file: var, keys: var): void {
        sheet.file = file;
        sheet.keys = keys;
        sheet.user = sheet.host.scopes.includes(null) ? "" : sheet.host.scopes[0];
        sheet.owner = "";
        sheet.group = "";
        sheet.units = [];
        sheet.problem = "";
        nameField.text = keys.length > 0 ? keys[0] : file.name.split("/").pop().replace(/\.[^.]*$/, "");
        modeField.text = "";
        pathField.text = "";
        sheet.open();
    }

    function submit(): void {
        sheet.problem = sheet.secrets.declare({
            file: sheet.file.file,
            user: sheet.user.length > 0 ? sheet.user : null,
            keys: sheet.keys,
            name: nameField.text,
            owner: sheet.system ? sheet.owner : "",
            group: sheet.system ? sheet.group : "",
            mode: modeField.text.trim(),
            path: sheet.single ? pathField.text.trim() : "",
            units: sheet.system ? sheet.units : []
        });

        if (sheet.problem.length === 0)
            sheet.close();
    }

    function choices(names: var, none: string): var {
        return [
            {
                value: "",
                label: none
            }
        ].concat(names.map(name => ({
                    value: name,
                    label: name
                })));
    }

    objectName: "declareSheet"
    title: sheet.single ? qsTr("Declare a Secret") : qsTr("Declare %1 Secrets").arg(sheet.keys.length)
    preferredWidth: Kirigami.Units.gridUnit * 34
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    customFooterActions: [
        Kirigami.Action {
            text: qsTr("Stage")
            icon.name: "list-add"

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

        Controls.Label {
            Layout.fillWidth: true
            Layout.preferredWidth: Kirigami.Units.gridUnit * 34
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: {
                const name = sheet.file?.name ?? "";

                if (sheet.keys.length === 0)
                    return qsTr("sops-nix places the whole file %1.").arg(name);

                return (sheet.single ? qsTr("From %1:") : qsTr("From %1, each with the name of its key:")).arg(name) + " " + sheet.keys.join(", ");
            }
        }

        InlineMessage {
            objectName: "declareUntracked"
            Layout.fillWidth: true
            visible: sheet.file?.untracked ?? false
            type: Kirigami.MessageType.Warning
            text: qsTr("The file is not in git, so Nix does not see it and the build fails. Add it to git first.")
        }

        GridLayout {
            Layout.fillWidth: true
            columns: 2
            columnSpacing: Kirigami.Units.largeSpacing
            rowSpacing: Kirigami.Units.smallSpacing

            FieldLabel {
                visible: scopePicker.visible
                text: qsTr("For:")
            }

            FilterPicker {
                id: scopePicker

                objectName: "declareScope"
                Layout.fillWidth: true
                visible: sheet.host.scopes.length > 1
                purpose: qsTr("For")
                options: sheet.host.scopes.map(user => ({
                            value: user ?? "",
                            label: user === null ? qsTr("The system") : qsTr("%1 (Home Manager)").arg(user)
                        }))
                currentValue: sheet.user

                onPicked: value => sheet.user = value
            }

            FieldLabel {
                visible: nameField.visible
                text: qsTr("Name:")
            }

            Controls.TextField {
                id: nameField

                objectName: "declareName"
                Layout.fillWidth: true
                visible: sheet.single
                Accessible.name: qsTr("Name of the secret")

                onTextEdited: sheet.problem = ""
                onAccepted: sheet.submit()
            }

            FieldLabel {
                visible: ownerPicker.visible
                text: qsTr("Owner:")
            }

            FilterPicker {
                id: ownerPicker

                objectName: "declareOwner"
                Layout.fillWidth: true
                visible: sheet.system
                purpose: qsTr("Owner")
                options: sheet.choices(sheet.host.users, qsTr("root (default)"))
                currentValue: sheet.owner

                onPicked: value => sheet.owner = value
            }

            FieldLabel {
                visible: groupPicker.visible
                text: qsTr("Group:")
            }

            FilterPicker {
                id: groupPicker

                objectName: "declareGroup"
                Layout.fillWidth: true
                visible: sheet.system
                purpose: qsTr("Group")
                options: sheet.choices(sheet.host.groups, qsTr("Group of the owner (default)"))
                currentValue: sheet.group

                onPicked: value => sheet.group = value
            }

            FieldLabel {
                text: qsTr("Mode:")
            }

            Controls.TextField {
                id: modeField

                objectName: "declareMode"
                Layout.fillWidth: true
                placeholderText: qsTr("0400, only the owner can read it")
                Accessible.name: qsTr("Mode")

                onTextEdited: sheet.problem = ""
                onAccepted: sheet.submit()
            }

            FieldLabel {
                visible: pathField.visible
                text: qsTr("Path:")
            }

            Controls.TextField {
                id: pathField

                objectName: "declarePath"
                Layout.fillWidth: true
                visible: sheet.single
                placeholderText: sheet.system ? "/run/secrets/" + nameField.text : qsTr("In the folder of sops-nix")
                Accessible.name: qsTr("Path")

                onTextEdited: sheet.problem = ""
                onAccepted: sheet.submit()
            }

            FieldLabel {
                visible: unitPicker.visible
                text: qsTr("Restart when it changes:")
            }

            ColumnLayout {
                Layout.fillWidth: true
                visible: sheet.system

                FilterPicker {
                    id: unitPicker

                    objectName: "declareUnit"
                    Layout.fillWidth: true
                    purpose: qsTr("Restart when it changes")
                    displayText: qsTr("Add a service")
                    options: sheet.host.units.filter(unit => !sheet.units.includes(unit)).map(unit => ({
                                value: unit,
                                label: unit
                            }))

                    onPicked: value => sheet.units = sheet.units.concat([value])
                }

                Flow {
                    Layout.fillWidth: true
                    visible: sheet.units.length > 0
                    spacing: Kirigami.Units.smallSpacing

                    Repeater {
                        model: sheet.units

                        delegate: Row {
                            id: unit

                            required property string modelData

                            LabelButton {
                                text: unit.modelData
                                icon.name: "list-remove"
                                Accessible.name: qsTr("Remove %1").arg(unit.modelData)

                                onClicked: sheet.units = sheet.units.filter(other => other !== unit.modelData)
                            }
                        }
                    }
                }
            }
        }

        ErrorMessage {
            objectName: "declareProblem"
            Layout.fillWidth: true
            problem: sheet.problem
        }
    }
}
