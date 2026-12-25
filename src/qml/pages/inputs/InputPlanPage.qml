pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../checkup"
import "known.js" as Known

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var inputsModel: page.app.inputsModel
    readonly property var adding: page.inputsModel.adding
    readonly property var plan: page.adding.plan
    readonly property bool ready: !!page.plan && !page.adding.done
    readonly property var changes: page.ready ? page.plan.changes : []
    readonly property var refusal: page.ready ? page.plan.refusal : null
    readonly property bool writing: page.ready && page.app.systemModel.operation === "fix-flake"

    signal closed

    title: page.plan && page.plan.removes ? qsTr("Remove Input") : qsTr("Review Input")

    actions: [
        Kirigami.Action {
            objectName: "applyInput"
            text: page.changes.length === 1 ? qsTr("Change 1 File") : qsTr("Change %1 Files").arg(page.changes.length)
            icon.name: "document-save"
            visible: page.ready
            enabled: !page.app.systemModel.running

            onTriggered: page.inputsModel.change_inputs()
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.closed()
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        LoadingMessage {
            objectName: "planLoading"
            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.gridUnit * 4
            visible: page.adding.running || page.writing
            text: page.writing ? qsTr("Changing the files…") : qsTr("Preparing the changes…")
            explanation: page.writing ? qsTr("Nix brings flake.lock in line with flake.nix. When that fails, flake.nix is put back.") : ""
        }

        ErrorMessage {
            objectName: "planError"
            Layout.fillWidth: true
            problem: page.adding.error
        }

        LinesToPaste {
            objectName: "linesByHand"
            Layout.fillWidth: true
            visible: page.adding.lines.length > 0
            app: page.app
            lines: page.adding.lines
        }

        Kirigami.InlineMessage {
            objectName: "planDone"
            Layout.fillWidth: true
            visible: page.adding.done
            type: Kirigami.MessageType.Positive
            text: {
                if (!page.adding.done)
                    return "";

                if (page.plan.removes)
                    return Helpers.richText(qsTr("%1 is no longer in flake.nix.").arg(page.plan.name));

                return Helpers.richText(page.plan.modules.length > 0 ? qsTr("%1 is in flake.nix. Its modules are staged. Apply them on the Changes page.").arg(page.plan.name) : qsTr("%1 is in flake.nix.").arg(page.plan.name));
            }

            actions: [
                Kirigami.Action {
                    text: qsTr("Show Changes")
                    icon.name: "document-edit"
                    visible: page.adding.done && page.plan.modules.length > 0

                    onTriggered: page.app.showSection("changes")
                }
            ]
        }

        ColumnLayout {
            objectName: "planRefusal"
            Layout.fillWidth: true
            visible: !!page.refusal
            spacing: Kirigami.Units.smallSpacing

            Kirigami.InlineMessage {
                objectName: "refusalReason"
                Layout.fillWidth: true
                visible: !!page.refusal
                type: Kirigami.MessageType.Warning
                text: page.refusal ? Helpers.richText(qsTr("The modules are left out. %1").arg(Known.refusal(page.plan))) : ""
            }

            Controls.Label {
                Layout.fillWidth: true
                visible: specialArgs.visible
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                text: page.refusal ? qsTr("Add this line to the call in flake.nix that creates %1, next to its modules. Outputs needs a name for all inputs, as in outputs = { nixpkgs, ... }@inputs. Then review the input again.").arg(page.refusal.host) : ""
            }

            LinesToPaste {
                id: specialArgs

                objectName: "specialArgs"
                Layout.fillWidth: true
                visible: !!page.refusal && page.refusal.reason === "no-inputs"
                app: page.app
                lines: Known.specialArgs(page.app.systemModel.kind)
            }

            Controls.Label {
                Layout.fillWidth: true
                visible: importLines.visible
                wrapMode: Text.Wrap
                text: qsTr("To import the modules yourself, add this to a file of the host that gets the argument inputs:")
            }

            LinesToPaste {
                id: importLines

                objectName: "importLines"
                Layout.fillWidth: true
                visible: !!page.refusal && page.refusal.reason !== "other-system"
                app: page.app
                lines: page.refusal ? page.refusal.lines : ""
            }
        }

        LabelButton {
            objectName: "openFlake"
            visible: !!page.adding.flake_file && (!!page.refusal || page.adding.lines.length > 0)
            text: qsTr("Open flake.nix")
            icon.name: "document-open"

            onClicked: page.app.optionModel.open_in_editor(page.adding.flake_file, 1)
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.ready
            wrapMode: Text.Wrap
            text: qsTr("The changes are not committed. When flake.nix changes, Nix brings flake.lock in line with it.")
        }

        FileChanges {
            Layout.fillWidth: true
            app: page.app
            plan: page.changes
        }
    }
}
