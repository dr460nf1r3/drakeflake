pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

Kirigami.Dialog {
    id: sheet

    required property var pulls
    // Two inputs can lock the same repository, such as nixpkgs and nixpkgs-stable.
    readonly property var choices: sheet.visible ? sheet.pulls.inputs_for(field.text) : []
    property string chosen: ""
    readonly property string input: sheet.choices.includes(sheet.chosen) ? sheet.chosen : sheet.choices[0] ?? ""
    readonly property bool adding: sheet.pulls.adding
    property bool sent: false

    function show(): void {
        field.text = "";
        sheet.sent = false;
        sheet.chosen = "";
        sheet.pulls.forget_add_error();
        sheet.open();
        field.forceActiveFocus();
    }

    function submit(): void {
        if (sheet.adding || field.text.trim().length === 0)
            return;

        sheet.sent = true;
        sheet.pulls.add(field.text, sheet.choices.length > 1 ? sheet.input : "");
    }

    objectName: "addPullSheet"
    title: qsTr("Track a Pull Request")
    preferredWidth: Kirigami.Units.gridUnit * 34
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    customFooterActions: [
        Kirigami.Action {
            objectName: "addPullConfirm"
            text: qsTr("Add")
            icon.name: "list-add"
            enabled: !sheet.adding && field.text.trim().length > 0

            onTriggered: sheet.submit()
        },
        Kirigami.Action {
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: sheet.close()
        }
    ]

    onClosed: sheet.pulls.cancel_add()
    onAddingChanged: {
        if (!sheet.adding && sheet.sent && sheet.pulls.add_error.length === 0)
            sheet.close();
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: qsTr("A number means nixpkgs. For another input, paste the address of the pull request.")
        }

        Controls.TextField {
            id: field

            objectName: "addPullField"
            Layout.fillWidth: true
            enabled: !sheet.adding
            placeholderText: "605218"
            Accessible.name: qsTr("Number or address")

            onTextEdited: {
                if (sheet.pulls.add_error.length > 0)
                    sheet.pulls.forget_add_error();
            }
            onAccepted: sheet.submit()
        }

        RowLayout {
            Layout.fillWidth: true
            visible: sheet.choices.length > 1
            spacing: Kirigami.Units.largeSpacing

            Controls.Label {
                text: qsTr("Input:")
            }

            FilterPicker {
                objectName: "addPullInput"
                Layout.fillWidth: true
                options: sheet.choices.map(name => ({
                            value: name,
                            label: name
                        }))
                currentValue: sheet.input
                purpose: qsTr("Input")

                onPicked: value => sheet.chosen = value
            }
        }

        RowLayout {
            Layout.fillWidth: true
            visible: sheet.adding

            Controls.BusyIndicator {
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Kirigami.Units.iconSizes.small
                running: sheet.adding
            }

            Controls.Label {
                Layout.fillWidth: true
                text: qsTr("Asking GitHub…")
            }
        }

        ErrorMessage {
            objectName: "addPullError"
            Layout.fillWidth: true
            problem: sheet.pulls.add_error
        }

        Controls.Label {
            objectName: "addPullInputs"
            Layout.fillWidth: true
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            text: qsTr("Inputs of this flake on GitHub: %1").arg(sheet.pulls.inputs.map(input => input.name + " (" + input.repo + ")").join(", "))
        }
    }
}
