pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

// What became of the last change.
Kirigami.InlineMessage {
    id: message

    required property var outcome
    // Why a change could not be planned or started.
    property string problem: ""
    property bool idle: true
    readonly property string result: message.outcome.state
    readonly property bool working: message.result === "writing" || message.result === "checking"
    readonly property var lines: [message.describe(), message.outcome.direnv.length > 0 ? Helpers.fill(qsTr("direnv was not allowed to load the folder: %1"), message.outcome.direnv) : "", message.problem].filter(line => line.length > 0)

    signal undoRequested
    signal dismissRequested

    function describe(): string {
        switch (message.result) {
        case "writing":
            return qsTr("Writing the files…");
        case "checking":
            return qsTr("Checking the shell…");
        case "ready":
            return qsTr("The shell can be used. The first start downloads its packages.");
        case "broken":
            return Helpers.fill(qsTr("The files are written, but the shell cannot be evaluated: %1"), message.outcome.detail);
        case "not-written":
            return qsTr("The files were not written. The Console says why.");
        case "undone":
            return qsTr("The change is undone.");
        }

        return "";
    }

    objectName: "shellOutcome"
    visible: message.lines.length > 0
    type: {
        if (message.problem.length > 0 || message.result === "broken" || message.result === "not-written")
            return Kirigami.MessageType.Error;

        if (message.outcome.direnv.length > 0)
            return Kirigami.MessageType.Warning;

        return message.result === "ready" ? Kirigami.MessageType.Positive : Kirigami.MessageType.Information;
    }
    text: Helpers.richLines(message.lines)

    actions: [
        Kirigami.Action {
            objectName: "undoShell"
            text: qsTr("Undo")
            icon.name: "edit-undo"
            visible: message.result === "broken"
            enabled: message.idle

            onTriggered: message.undoRequested()
        },
        Kirigami.Action {
            text: qsTr("Dismiss")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly
            visible: !message.working

            onTriggered: message.dismissRequested()
        }
    ]
}
