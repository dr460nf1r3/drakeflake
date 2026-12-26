pragma ComponentBehavior: Bound

import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Kirigami.InlineMessage {
    id: message

    required property var app
    readonly property var ownFiles: message.app.ownFilesModel
    readonly property var outcome: message.ownFiles.view.outcome
    readonly property bool settled: !["", "writing", "checking"].includes(message.outcome.state)

    objectName: "ownOutcome"
    Layout.fillWidth: true
    visible: message.outcome.state.length > 0
    type: {
        switch (message.outcome.state) {
        case "done":
        case "undone":
            return Kirigami.MessageType.Positive;
        case "different":
        case "remains":
        case "unknown":
            return Kirigami.MessageType.Warning;
        case "broken":
        case "failed":
            return Kirigami.MessageType.Error;
        default:
            return Kirigami.MessageType.Information;
        }
    }
    text: {
        const option = Helpers.richText(message.outcome.option);
        const detail = Helpers.richText(message.outcome.detail);

        switch (message.outcome.state) {
        case "writing":
            return qsTr("Writing the files…");
        case "checking":
            return qsTr("The files are written. Checking the new value…");
        case "done":
            return qsTr("The files are written, and the check found no problem.");
        case "different":
            return Helpers.fill(qsTr("The files are written, but %1 has another value: %2"), option, detail);
        case "remains":
            return message.outcome.detail.length > 0 ? Helpers.fill(qsTr("The files are written, but %1 is still set by %2"), option, detail) : Helpers.fill(qsTr("The files are written, but %1 is still there. A module sets it."), option);
        case "broken":
            return message.outcome.detail.length > 0 ? Helpers.fill(qsTr("The files are written, but %1 can no longer be evaluated: %2"), option, detail) : Helpers.fill(qsTr("The files are written, but %1 can no longer be evaluated."), option);
        case "unknown":
            return Helpers.fill(qsTr("The files are written, but the new value was not checked: %1"), detail);
        case "failed":
            return qsTr("The files were not changed. See the Console for details.");
        case "undone":
            return qsTr("The files are as they were before.");
        default:
            return "";
        }
    }

    // The built-in close button writes `visible` and ends its binding.
    actions: [
        Kirigami.Action {
            objectName: "undoOwn"
            text: qsTr("Undo")
            icon.name: "edit-undo"
            visible: ["different", "remains", "broken", "unknown"].includes(message.outcome.state)
            enabled: !message.app.systemModel.running

            onTriggered: message.ownFiles.undo()
        },
        Kirigami.Action {
            text: qsTr("Dismiss")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly
            visible: message.settled

            onTriggered: message.ownFiles.dismiss()
        }
    ]
}
