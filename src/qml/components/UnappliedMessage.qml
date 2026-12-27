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
    // The Overview asks about an older start, and that message already names both generations.
    readonly property bool explained: message.leadsToChanges && message.system.unapplied === Kinds.appliedNextBoot && message.app.rescueModel?.active === true && message.app.rescueModel.state?.asked === false

    objectName: "unappliedMessage"
    visible: message.system.unapplied.length > 0 && !message.system.running && !message.explained
    type: message.failed ? Kirigami.MessageType.Error : message.system.unapplied === Kinds.outcomeCancelled ? Kirigami.MessageType.Warning : Kirigami.MessageType.Information
    text: {
        switch (message.system.unapplied) {
        case Kinds.outcomeFailed:
            return qsTr("Applying failed. The changes are in your files, but the running system does not use them.");
        case Kinds.outcomeCancelled:
            switch (message.system.apply_stop) {
            case Kinds.stopNoRights:
                return qsTr("No administrator rights were given. The changes are in your files, but the running system does not use them.");
            case Kinds.stopWentBack:
                return qsTr("The new system was not kept. The changes are in your files, but the running system does not use them.");
            default:
                return qsTr("Applying was cancelled. The changes are in your files, but the running system does not use them.");
            }
        case Kinds.appliedNextBoot:
            return qsTr("The saved changes start with the next boot. Until then, the previous system runs.");
        case Kinds.appliedUntilReboot:
            return qsTr("The saved changes run until the next boot. Then the previous system starts again. Rebuild and switch to keep them.");
        case Kinds.appliedOlderRuns:
            return qsTr("An older generation runs, without the saved changes. Rebuild to use them, or switch to the newer generation.");
        case Kinds.appliedGone:
            return qsTr("The saved changes no longer run, and no generation has them. Rebuild and switch to use them.");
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
