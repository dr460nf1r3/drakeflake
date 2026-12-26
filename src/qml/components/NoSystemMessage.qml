import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../main/helpers.js" as Helpers

LoadingMessage {
    id: message

    required property var app

    objectName: "noSystem"
    visible: message.app.systemModel.target_error.length > 0
    busy: false
    icon.name: "data-error"
    text: message.app.systemModel.flake.length > 0 ? qsTr("The system could not be loaded") : qsTr("No system selected")
    explanation: Helpers.richText(message.app.systemModel.target_error)

    helpfulAction: Kirigami.Action {
        text: qsTr("Open Settings")
        icon.name: "settings-configure"

        onTriggered: message.app.showSettings("system")
    }

    LabelButton {
        objectName: "noSystemSetup"
        Layout.alignment: Qt.AlignHCenter
        text: qsTr("Setup Assistant…")
        icon.name: "tools-wizard"

        onClicked: message.app.setupOpen = true
    }

    LoadExplanation {
        Layout.fillWidth: true
        app: message.app
    }
}
