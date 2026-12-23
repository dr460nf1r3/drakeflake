pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

Kirigami.Dialog {
    id: sheet

    required property var secrets
    property string problem: ""

    function show(): void {
        field.text = "secrets/";
        sheet.problem = "";
        sheet.open();
        field.forceActiveFocus();
    }

    function submit(): void {
        if (!confirm.enabled)
            return;

        sheet.problem = sheet.secrets.create(field.text);

        if (sheet.problem.length === 0)
            sheet.close();
    }

    objectName: "newSecretSheet"
    title: qsTr("New Encrypted File")
    preferredWidth: Kirigami.Units.gridUnit * 30
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    customFooterActions: [
        Kirigami.Action {
            id: confirm

            objectName: "newSecretConfirm"
            text: qsTr("Open in sops")
            icon.name: "document-edit"
            enabled: field.text.trim().length > 0 && !field.text.trim().endsWith("/")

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
            wrapMode: Text.Wrap
            text: qsTr("The path inside the flake. A rule in .sops.yaml has to match it.")
        }

        Controls.TextField {
            id: field

            objectName: "newSecretField"
            Layout.fillWidth: true
            placeholderText: qsTr("secrets/wifi.yaml")
            Accessible.name: qsTr("Path inside the flake")

            onTextEdited: sheet.problem = ""
            onAccepted: sheet.submit()
        }

        ErrorMessage {
            objectName: "newSecretProblem"
            Layout.fillWidth: true
            problem: sheet.problem
        }
    }
}
