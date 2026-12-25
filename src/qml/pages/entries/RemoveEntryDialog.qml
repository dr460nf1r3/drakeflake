pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../../main/helpers.js" as Helpers

Kirigami.PromptDialog {
    id: dialog

    property var row: ({})

    signal confirmed(string entry)

    function ask(row: var): void {
        dialog.row = row;
        dialog.open();
    }

    objectName: "removeEntryDialog"
    title: qsTr("Remove %1?").arg(dialog.row.label ?? "")
    subtitle: Helpers.richText(dialog.row.risk === "user" ? qsTr("You are logged in as this user. Without the entry the account can lose its password, its groups and its shell, and you may not be able to log in again.") : qsTr("The system needs this file system to start. Without the entry it may not boot."))
    standardButtons: Kirigami.Dialog.NoButton

    // No button is the default, so Enter never removes anything.
    customFooterActions: [
        Kirigami.Action {
            text: qsTr("Remove")
            icon.name: "edit-delete"

            onTriggered: {
                dialog.close();
                dialog.confirmed(dialog.row.option);
            }
        },
        Kirigami.Action {
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: dialog.close()
        }
    ]
}
