import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../main/helpers.js" as Helpers

Kirigami.PlaceholderMessage {
    id: message

    required property var app

    objectName: "noSystem"
    visible: message.app.systemModel.target_error.length > 0
    icon.name: "data-error"
    text: qsTr("No system selected")
    explanation: Helpers.richText(message.app.systemModel.target_error)

    helpfulAction: Kirigami.Action {
        text: qsTr("Open Settings")
        icon.name: "settings-configure"

        onTriggered: message.app.showSettings("system")
    }

    LoadExplanation {
        Layout.fillWidth: true
        app: message.app
    }
}
