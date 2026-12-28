pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "open.js" as OwnFiles

RowLayout {
    id: actions

    required property var app
    required property var setting

    signal removeRequested

    spacing: Kirigami.Units.largeSpacing

    IconButton {
        objectName: "moveSetting"
        visible: actions.setting.kind === "option" && actions.setting.specialisation.length === 0
        enabled: {
            void actions.app.changeModel.revision;
            return actions.app.changeModel.option_state(actions.setting.name) === "managed";
        }
        text: qsTr("Move to My Files…")
        icon.name: "document-save-as"

        onClicked: OwnFiles.move(actions.app, actions.setting.name)
    }

    IconButton {
        objectName: "removeSetting"
        enabled: !actions.setting.removed
        text: qsTr("Stage Removal")
        icon.name: "edit-delete"

        onClicked: actions.removeRequested()
    }
}
