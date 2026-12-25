pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "form.js" as Form

Kirigami.Dialog {
    id: dialog

    required property var options
    required property string parentName
    // The names that are in use, as Nix writes them.
    required property var taken
    property alias text: field.text
    readonly property string entry: dialog.options.entry_name(dialog.parentName, field.text.trim())
    readonly property string nameProblem: Form.nameProblem(dialog.parentName, field.text.trim())
    readonly property bool exists: dialog.taken.includes(dialog.entry)

    signal named(string entry)

    function show(): void {
        field.text = "";
        dialog.open();
        field.forceActiveFocus();
    }

    function submit(): void {
        if (!confirm.enabled)
            return;

        dialog.close();
        dialog.named(dialog.entry);
    }

    objectName: "newEntryDialog"
    title: qsTr("Add Entry")
    preferredWidth: Kirigami.Units.gridUnit * 28
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    customFooterActions: [
        Kirigami.Action {
            id: confirm

            text: qsTr("Continue")
            icon.name: "go-next"
            enabled: field.text.trim().length > 0 && !dialog.exists && dialog.nameProblem.length === 0

            onTriggered: dialog.submit()
        },
        Kirigami.Action {
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: dialog.close()
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: {
                switch (dialog.parentName) {
                case "users.users":
                    return qsTr("The login name of the user.");
                case "fileSystems":
                    return qsTr("The folder where the file system appears.");
                case "services.nginx.virtualHosts":
                    return qsTr("The domain of the site.");
                default:
                    return qsTr("The name of the new entry.");
                }
            }
        }

        Controls.TextField {
            id: field

            Layout.fillWidth: true
            placeholderText: {
                switch (dialog.parentName) {
                case "users.users":
                    return "alice";
                case "fileSystems":
                    return "/mnt/data";
                case "services.nginx.virtualHosts":
                    return "example.org";
                default:
                    return "";
                }
            }
            Accessible.name: qsTr("Name of the entry")

            onAccepted: dialog.submit()
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: field.text.trim().length > 0 && !dialog.exists
            textFormat: Text.PlainText
            wrapMode: Text.WrapAnywhere
            font.family: Kirigami.Theme.fixedWidthFont.family
            opacity: 0.75
            text: dialog.entry
        }

        ErrorMessage {
            Layout.fillWidth: true
            problem: dialog.exists && field.text.trim().length > 0 ? qsTr("%1 exists already. Open it in the list of all entries.").arg(field.text.trim()) : dialog.nameProblem
        }
    }
}
