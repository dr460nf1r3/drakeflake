pragma ComponentBehavior: Bound

import org.kde.kirigami as Kirigami

import "../main/kinds.js" as Kinds

InlineMessage {
    id: message

    required property var app
    // Off on the Changes page, which has the button to rebuild itself.
    property bool leadsToChanges: false
    readonly property var system: message.app.systemModel
    readonly property bool failed: message.system.unapplied === Kinds.outcomeFailed

    objectName: "unappliedMessage"
    visible: message.system.unapplied.length > 0 && !message.system.running
    type: message.failed ? Kirigami.MessageType.Error : message.system.unapplied === Kinds.outcomeCancelled ? Kirigami.MessageType.Warning : Kirigami.MessageType.Information
    text: {
        switch (message.system.unapplied) {
        case Kinds.outcomeFailed:
            return qsTr("Applying failed. The changes are in your files, but the running system does not use them.");
        case Kinds.outcomeCancelled:
            return qsTr("Applying was cancelled. The changes are in your files, but the running system does not use them.");
        default:
            return qsTr("Saved changes are not applied yet. The running system stays as it is until you rebuild.");
        }
    }

    actions: [
        Kirigami.Action {
            objectName: "unappliedChanges"
            text: qsTr("Show Changes")
            icon.name: "document-edit"
            visible: message.leadsToChanges

            onTriggered: message.app.showSection("changes")
        },
        Kirigami.Action {
            objectName: "unappliedConsole"
            text: qsTr("Show Console")
            icon.name: "dialog-scripts"
            visible: message.failed && message.system.last_result === Kinds.outcomeFailed

            onTriggered: message.app.showSection("log")
        },
        Kirigami.Action {
            objectName: "unappliedRestore"
            text: qsTr("Restore Previous File")
            icon.name: "document-revert"
            visible: message.system.can_restore && !message.leadsToChanges
            tooltip: qsTr("Put the generated file back as it was before, and stage the changes again")

            onTriggered: message.system.restore_backup()
        }
    ]
}
