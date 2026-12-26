import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../main/helpers.js" as Helpers

LoadingMessage {
    id: message

    required property var app
    required property var options

    objectName: "optionIndexMessage"
    visible: message.options.size === 0 && message.app.systemModel.target_error.length === 0
    busy: message.options.error.length === 0
    icon.name: message.busy ? "" : "data-error"
    text: message.busy ? qsTr("Loading options…") : qsTr("Could not load the options")
    explanation: message.busy ? qsTr("The option index is built from your system flake. The first run can take a minute.") : Helpers.richText(message.options.error)

    helpfulAction: Kirigami.Action {
        enabled: !message.busy
        text: qsTr("Try Again")
        icon.name: "view-refresh"

        onTriggered: message.app.systemModel.reload()
    }

    LoadExplanation {
        Layout.fillWidth: true
        app: message.app
    }
}
