pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../packages"
import "words.js" as Words

// What the user should know or decide before the recipe is staged.
ColumnLayout {
    id: notices

    required property var app
    required property var info
    readonly property alias dialog: policyDialog

    spacing: Kirigami.Units.smallSpacing

    PolicyDialog {
        id: policyDialog

        changes: notices.app.changeModel
    }

    InlineMessage {
        objectName: "recipeNobody"
        Layout.fillWidth: true
        visible: notices.info?.needs_user === true && notices.info.users.length === 0
        type: Kirigami.MessageType.Warning
        text: qsTr("The recipe sets something for a user, but your configuration has none who can log in. Add a user first.")
    }

    Repeater {
        model: notices.info?.refusals ?? []

        delegate: InlineMessage {
            required property string modelData

            objectName: "recipeRefusal"
            Layout.fillWidth: true
            visible: true
            type: Kirigami.MessageType.Error
            text: Helpers.richText(Words.translate(modelData))
        }
    }

    Repeater {
        model: notices.info?.inputs ?? []

        delegate: InlineMessage {
            id: input

            required property var modelData

            objectName: "recipeInput"
            Layout.fillWidth: true
            visible: true
            type: Kirigami.MessageType.Warning
            text: Helpers.richText(Helpers.fill(qsTr("The recipe needs the flake %1 with its module %2. Add it to your inputs, apply that, and come back."), input.modelData.flake, input.modelData.module))

            actions: [
                Kirigami.Action {
                    objectName: "recipeAddInput"
                    text: qsTr("Add Input…")
                    icon.name: "list-add"

                    onTriggered: {
                        notices.app.showSection("inputs");
                        notices.app.sectionPages.inputs.add(input.modelData.flake);
                    }
                }
            ]
        }
    }

    Repeater {
        model: notices.info?.conflicts ?? []

        delegate: InlineMessage {
            id: conflict

            required property var modelData

            objectName: "recipeConflict"
            Layout.fillWidth: true
            visible: true
            type: conflict.modelData.off ? Kirigami.MessageType.Information : Kirigami.MessageType.Warning
            text: {
                const option = conflict.modelData.option;

                if (conflict.modelData.off)
                    return Helpers.richText(Helpers.fill(qsTr("%1 will be turned off."), option));

                if (conflict.modelData.title.length === 0)
                    return Helpers.richText(Helpers.fill(qsTr("%1 is on. It does not work together with this recipe."), option));

                return Helpers.richText(Helpers.fill(qsTr("%1 is on. Only one of its kind can run (%2)."), option, Words.translate(conflict.modelData.title)));
            }

            actions: [
                Kirigami.Action {
                    objectName: "recipeTurnOff"
                    text: conflict.modelData.off ? qsTr("Leave It On") : qsTr("Turn It Off")
                    icon.name: conflict.modelData.off ? "edit-undo" : "process-stop"

                    onTriggered: notices.app.recipesModel.turn_off(conflict.modelData.option, !conflict.modelData.off)
                }
            ]
        }
    }

    Repeater {
        model: notices.info?.problems ?? []

        delegate: InlineMessage {
            id: problem

            required property var modelData

            objectName: "recipeUnfree"
            Layout.fillWidth: true
            visible: true
            type: Kirigami.MessageType.Warning
            text: Helpers.richText(Helpers.fill(qsTr("The recipe needs %1, which is unfree. Your configuration does not allow it, so the build would fail."), problem.modelData.attr))

            actions: [
                Kirigami.Action {
                    objectName: "recipeAllow"
                    text: qsTr("Allow…")
                    icon.name: "lock"

                    onTriggered: policyDialog.show(problem.modelData)
                }
            ]
        }
    }

    Controls.Label {
        objectName: "recipeGroups"
        Layout.fillWidth: true
        visible: text.length > 0
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        text: {
            const rooted = (notices.info?.groups ?? []).filter(group => group.root).map(group => group.name);
            return rooted.length > 0 ? Helpers.fill(qsTr("Members of the group %1 can become root without a password."), rooted.join(", ")) : "";
        }
    }

    Repeater {
        model: notices.info?.notes ?? []

        delegate: Controls.Label {
            required property string modelData

            objectName: "recipeNote"
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
            text: Words.translate(modelData)
        }
    }
}
