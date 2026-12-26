pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../main/helpers.js" as Helpers

Kirigami.Dialog {
    id: sheet

    required property var changes
    readonly property string name: field.text.trim()
    readonly property string problem: sheet.name.length > 0 ? sheet.changes.check_specialisation(sheet.name) : ""

    signal named(string name)

    function show(): void {
        field.text = "";
        sheet.open();
        field.forceActiveFocus();
    }

    function submit(): void {
        if (sheet.name.length === 0 || sheet.problem.length > 0)
            return;

        const name = sheet.name;
        sheet.close();
        sheet.named(name);
    }

    objectName: "specialisationDialog"
    title: qsTr("New Specialisation")
    preferredWidth: Kirigami.Units.gridUnit * 28
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    customFooterActions: [
        Kirigami.Action {
            objectName: "specialisationConfirm"
            text: qsTr("Use Name")
            icon.name: "dialog-ok-apply"
            enabled: sheet.name.length > 0 && sheet.problem.length === 0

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
            Layout.preferredWidth: Kirigami.Units.gridUnit * 28
            wrapMode: Text.Wrap
            text: qsTr("A specialisation is a named variant of the system. It has all normal settings plus its own, and you switch to it without a rebuild. It exists as soon as something is staged in it.")
        }

        Controls.TextField {
            id: field

            objectName: "specialisationField"
            Layout.fillWidth: true
            placeholderText: qsTr("For example gaming")
            Accessible.name: qsTr("Name of the specialisation")

            onAccepted: sheet.submit()
        }

        Kirigami.InlineMessage {
            objectName: "specialisationProblem"
            Layout.fillWidth: true
            visible: sheet.problem.length > 0
            type: Kirigami.MessageType.Error
            text: Helpers.richText(sheet.problem)
        }
    }
}
