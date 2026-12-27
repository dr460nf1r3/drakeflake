pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../review"
import "known.js" as Known

ReviewPage {
    id: page

    readonly property var inputsModel: page.app.inputsModel
    readonly property var adding: page.inputsModel.adding
    readonly property var input: page.adding.plan
    readonly property bool ready: !!page.input && !page.adding.done
    readonly property var kept: page.ready ? page.input.refusal : null
    readonly property bool writing: page.ready && page.app.systemModel.operation === "fix-flake"

    title: page.input && page.input.removes ? qsTr("Remove Input") : qsTr("Review Input")
    plan: page.ready ? page.input.changes : []
    busy: page.adding.running || page.writing
    busyText: page.writing ? qsTr("Changing the files…") : qsTr("Preparing the changes…")
    busyExplanation: page.writing ? qsTr("Nix brings flake.lock in line with flake.nix. When that fails, flake.nix is put back.") : ""
    problem: page.adding.error
    detailed: page.adding.done || !!page.kept || page.adding.lines.length > 0 || page.adding.used.length > 0

    onConfirmed: page.inputsModel.change_inputs()

    LinesToPaste {
        objectName: "linesByHand"
        Layout.fillWidth: true
        visible: page.adding.lines.length > 0
        app: page.app
        lines: page.adding.lines
    }

    InlineMessage {
        objectName: "planDone"
        Layout.fillWidth: true
        visible: page.adding.done
        type: Kirigami.MessageType.Positive
        text: {
            if (!page.adding.done)
                return "";

            if (page.input.removes)
                return Helpers.richText(qsTr("%1 is no longer in flake.nix.").arg(page.input.name));

            return Helpers.richText(page.input.modules.length > 0 ? qsTr("%1 is in flake.nix. Its modules are staged. Apply them on the Changes page.").arg(page.input.name) : qsTr("%1 is in flake.nix.").arg(page.input.name));
        }

        actions: [
            Kirigami.Action {
                text: qsTr("Show Changes")
                icon.name: "document-edit"
                visible: page.adding.done && page.input.modules.length > 0

                onTriggered: page.app.showSection("changes")
            }
        ]
    }

    ColumnLayout {
        objectName: "planRefusal"
        Layout.fillWidth: true
        visible: !!page.kept
        spacing: Kirigami.Units.smallSpacing

        InlineMessage {
            objectName: "refusalReason"
            Layout.fillWidth: true
            visible: !!page.kept
            type: Kirigami.MessageType.Warning
            text: page.kept ? Helpers.richText(qsTr("The modules are left out. %1").arg(Known.refusal(page.input))) : ""
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: specialArgs.visible
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            // drakeflake-lint: allow(ui-text) The dots are Nix code.
            text: page.kept ? qsTr("Add this line to the call in flake.nix that creates %1, next to its modules. Outputs needs a name for all inputs, as in outputs = { nixpkgs, ... }@inputs. Then review the input again.").arg(page.kept.host) : ""
        }

        LinesToPaste {
            id: specialArgs

            objectName: "specialArgs"
            Layout.fillWidth: true
            visible: !!page.kept && page.kept.reason === "no-inputs"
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
            visible: !!page.kept && page.kept.reason !== "other-system"
            app: page.app
            lines: page.kept ? page.kept.lines : ""
        }
    }

    Repeater {
        model: page.adding.used

        // Breeze reads the parent of a button, which a Repeater takes away first.
        delegate: Row {
            id: user

            required property var modelData

            LabelButton {
                objectName: "openUser"
                text: qsTr("Open %1").arg(user.modelData.file)
                icon.name: "document-open"

                onClicked: page.app.optionModel.open_in_editor(user.modelData.path, 1)
            }
        }
    }

    LabelButton {
        objectName: "openFlake"
        visible: !!page.adding.flake_file && (!!page.kept || page.adding.lines.length > 0)
        text: qsTr("Open flake.nix")
        icon.name: "document-open"

        onClicked: page.app.optionModel.open_in_editor(page.adding.flake_file, 1)
    }
}
