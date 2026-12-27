pragma ComponentBehavior: Bound

import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/kinds.js" as Kinds

// How the last save without a rebuild ended.
InlineMessage {
    id: message

    required property var app
    readonly property var system: message.app.systemModel
    readonly property bool saving: message.system.running && message.system.operation === "save"
    readonly property int count: message.app.changeModel.count
    property string result: ""

    objectName: "saveOutcome"
    visible: message.result.length > 0 && message.system.unapplied.length === 0
    type: message.result === Kinds.outcomeOk ? Kirigami.MessageType.Positive : message.result === Kinds.outcomeCancelled ? Kirigami.MessageType.Warning : Kirigami.MessageType.Error
    text: {
        switch (message.result) {
        case Kinds.outcomeOk:
            return qsTr("The changes are saved.");
        case Kinds.outcomeCancelled:
            return qsTr("Saving was cancelled.");
        default:
            return qsTr("The changes could not be saved.");
        }
    }

    // The built-in close button writes `visible` and ends its binding.
    actions: [
        Kirigami.Action {
            objectName: "saveConsole"
            text: qsTr("Show Console")
            icon.name: "dialog-scripts"
            visible: message.result !== Kinds.outcomeOk

            onTriggered: message.app.showSection("log")
        },
        Kirigami.Action {
            text: qsTr("Dismiss")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: message.result = ""
        }
    ]

    onCountChanged: {
        if (message.count > 0 || message.result !== Kinds.outcomeOk)
            message.result = "";
    }
    onSavingChanged: message.result = message.saving ? "" : message.system.last_result
}
