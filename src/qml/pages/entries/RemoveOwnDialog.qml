pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "own.js" as Own

Kirigami.PromptDialog {
    id: dialog

    required property var app
    required property string parentName
    property string entry: ""
    property var place: null
    readonly property string risk: dialog.place?.risk ?? "none"
    readonly property string warning: Own.removalWarning(dialog.parentName, dialog.risk, dialog.app.macos === true)

    // Only what goes beyond the configuration is asked for, since the review follows anyway.
    function ask(entry: string, place: var): void {
        dialog.entry = entry;
        dialog.place = place;

        if (dialog.warning.length > 0)
            dialog.open();
        else
            Own.remove(dialog.app, entry, place);
    }

    objectName: "removeOwnDialog"
    title: Helpers.fill(qsTr("Remove %1?"), dialog.entry.slice(dialog.parentName.length + 1))
    preferredWidth: Kirigami.Units.gridUnit * 24
    standardButtons: Kirigami.Dialog.NoButton

    // No button is the default, so Enter never removes anything.
    customFooterActions: [
        Kirigami.Action {
            text: qsTr("Show the Change…")
            icon.name: "document-preview"

            onTriggered: {
                dialog.close();
                Own.remove(dialog.app, dialog.entry, dialog.place);
            }
        },
        Kirigami.Action {
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: dialog.close()
        }
    ]

    Kirigami.InlineMessage {
        objectName: "removeOwnWarning"
        Layout.fillWidth: true
        visible: true
        type: dialog.risk === "none" ? Kirigami.MessageType.Warning : Kirigami.MessageType.Error
        text: Helpers.richText(dialog.warning)
    }
}
