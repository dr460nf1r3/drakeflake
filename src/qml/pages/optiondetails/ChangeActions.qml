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

    required property bool editable
    required property bool expressionMode
    required property string kind
    required property string validation
    required property string stageError
    required property bool dirty
    required property string stagedState
    required property string checkStatus
    required property string checkMessage
    property bool movable: false

    signal stageRequested
    signal revertRequested
    signal unstageRequested
    signal removeRequested
    signal moveRequested
    signal writeRequested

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

        // A Flow puts its items at the top of the line, and a tag is lower than a button.
        Item {
            visible: changeActions.dirty
            width: Math.min(notStaged.implicitWidth, parent.width)
            height: stage.height

            Tag {
                id: notStaged

                objectName: "notStaged"
                anchors.verticalCenter: parent.verticalCenter
                text: qsTr("not staged")
                tone: "warning"
            }
        }

        LabelButton {
            id: stage

            objectName: "stageChange"
            text: changeActions.stagedState === Kinds.stagedSet ? qsTr("Update Staged Change") : qsTr("Stage Change")
            icon.name: "dialog-ok-apply"
            highlighted: true
            enabled: changeActions.dirty && changeActions.validation.length === 0

            onClicked: changeActions.stageRequested()
        }

        LabelButton {
            objectName: "writeToMyFile"
            visible: changeActions.movable
            text: qsTr("Write to My File…")
            icon.name: "document-save"
            enabled: changeActions.dirty && changeActions.validation.length === 0 && changeActions.stagedState.length === 0

            onClicked: changeActions.writeRequested()
        }

        LabelButton {
            text: qsTr("Revert")
            icon.name: "document-revert"
            enabled: changeActions.dirty

            onClicked: changeActions.revertRequested()
        }

        LabelButton {
            visible: changeActions.stagedState === Kinds.stagedSet || changeActions.stagedState === Kinds.stagedReset
            text: qsTr("Unstage")
            icon.name: "edit-undo"

            onClicked: changeActions.unstageRequested()
        }

        LabelButton {
            visible: changeActions.stagedState === Kinds.stagedManaged
            text: qsTr("Remove from DrakeFlake File")
            icon.name: "edit-delete"

            onClicked: changeActions.removeRequested()
        }

        LabelButton {
            objectName: "moveToMyFiles"
            visible: changeActions.movable && changeActions.stagedState === Kinds.stagedManaged
            text: qsTr("Move to My Files…")
            icon.name: "document-save-as"

            onClicked: changeActions.moveRequested()
        }
    }

    Controls.Label {
        objectName: "writeHint"
        Layout.fillWidth: true
        visible: changeActions.editable && changeActions.movable && changeActions.dirty && changeActions.stagedState.length > 0
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: changeActions.stagedState === Kinds.stagedManaged ? qsTr("DrakeFlake manages this setting. To put it into a file of yours, use “Move to My Files…”.") : qsTr("The setting has a staged change. Unstage it to write it to a file of yours, or save it and use “Move to My Files…”.")
    }

    Kirigami.InlineMessage {
        Layout.fillWidth: true
        objectName: "checkMessage"
        visible: changeActions.checkStatus.length > 0
        type: changeActions.checkStatus === Kinds.checkOk ? Kirigami.MessageType.Positive : changeActions.checkStatus === Kinds.checkInvalid || changeActions.checkStatus === Kinds.checkFailed ? Kirigami.MessageType.Error : Kirigami.MessageType.Information
        text: {
            const [message, ...details] = changeActions.checkMessage.split("\n");
            return details.length === 0 ? Helpers.richText(message) : Helpers.richText(message) + "<br><small><tt>" + details.map(Helpers.escapeHtml).join("<br>") + "</tt></small>";
        }
    }
}
