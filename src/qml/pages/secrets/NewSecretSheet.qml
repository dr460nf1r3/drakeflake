pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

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
        sheet.problem = sheet.secrets.create(field.text);

        if (sheet.problem.length === 0)
            sheet.close();
    }

    objectName: "newSecretSheet"
    title: qsTr("New encrypted file")
    preferredWidth: Kirigami.Units.gridUnit * 30
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    customFooterActions: [
        Kirigami.Action {
            objectName: "newSecretConfirm"
            text: qsTr("Open in sops")
            icon.name: "document-edit"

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

        Controls.Label {
            objectName: "newSecretProblem"
            Layout.fillWidth: true
            visible: sheet.problem.length > 0
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: sheet.problem
            color: Kirigami.Theme.negativeTextColor
        }
    }
}
