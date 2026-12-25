pragma ComponentBehavior: Bound

import QtQuick

import "../../components"
import "../secrets"

LabelButton {
    id: button

    required property var app
    required property var info
    required property bool editable

    signal staged

    objectName: "useSecret"
    visible: button.editable && button.app.secretsModel.takes(button.info.name)
    text: qsTr("Use a Secret…")
    icon.name: "lock"

    onClicked: sheet.showOption({
        name: button.info.name,
        type: button.info.type
    })

    UseSecretSheet {
        id: sheet

        app: button.app

        onStaged: button.staged()
    }
}
