pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds

ColumnLayout {
    id: changeActions

    required property var app
    required property bool editable
    required property bool expressionMode
    required property string kind
    required property string validation
    required property string stageError
    required property bool dirty
    required property string stagedState
    required property string checkStatus
    required property string checkMessage

    signal stageRequested
    signal revertRequested
    signal unstageRequested
    signal removeRequested

    // An empty group would still add spacing in the page's column.
    visible: changeActions.editable || changeActions.checkStatus.length > 0
    spacing: Kirigami.Units.largeSpacing

    Controls.Label {
        id: hint

        Layout.fillWidth: true
        visible: changeActions.editable && hint.text.length > 0
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: {
            if (changeActions.expressionMode)
                return qsTr("Written as typed, in parentheses. The names config, lib and pkgs are in scope. It is parsed and type-checked before saving.");
            if (changeActions.kind === "raw")
                return qsTr("Entered as a Nix expression. It is syntax-checked before saving.");
            return "";
        }
    }

    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: changeActions.editable && (changeActions.validation.length > 0 || changeActions.stageError.length > 0)
        type: Kirigami.MessageType.Error
        text: Helpers.richText(changeActions.stageError.length > 0 ? changeActions.stageError : changeActions.validation)
    }

    Flow {
        Layout.fillWidth: true
        visible: changeActions.editable
        spacing: Kirigami.Units.smallSpacing

        LabelButton {
            text: changeActions.stagedState === Kinds.stagedSet ? qsTr("Update staged change") : qsTr("Stage change")
            icon.name: "dialog-ok-apply"
            highlighted: true
            enabled: changeActions.dirty && changeActions.validation.length === 0

            onClicked: changeActions.stageRequested()
        }

        LabelButton {
            text: qsTr("Revert")
            icon.name: "edit-undo"
            enabled: changeActions.dirty

            onClicked: changeActions.revertRequested()
        }

        LabelButton {
            visible: changeActions.stagedState === Kinds.stagedSet || changeActions.stagedState === Kinds.stagedReset
            text: qsTr("Unstage")
            icon.name: "edit-clear"

            onClicked: changeActions.unstageRequested()
        }

        LabelButton {
            visible: changeActions.stagedState === Kinds.stagedManaged
            text: qsTr("Remove from DrakeFlake file")
            icon.name: "edit-delete"

            onClicked: changeActions.removeRequested()
        }
    }

    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: changeActions.checkStatus.length > 0
        type: changeActions.checkStatus === Kinds.checkOk ? Kirigami.MessageType.Positive : changeActions.checkStatus === Kinds.checkInvalid || changeActions.checkStatus === Kinds.checkFailed ? Kirigami.MessageType.Error : Kirigami.MessageType.Information
        text: Helpers.richText(changeActions.checkMessage)
    }
}
