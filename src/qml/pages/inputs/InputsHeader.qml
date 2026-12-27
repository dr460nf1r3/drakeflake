pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "steps.js" as Steps

ListHeader {
    id: header

    required property var app
    required property string message
    required property bool updated
    required property bool nothingUpdated
    required property bool guidedOpen
    required property bool busy
    required property bool checking
    required property int inputCount
    required property int updatableCount

    signal rebuildRequested(string mode)
    signal guidedRequested
    signal messageDismissed
    signal nothingUpdatedDismissed

    spacing: Kirigami.Units.smallSpacing

    InlineMessage {
        objectName: "inputsMessage"
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.largeSpacing
        Layout.bottomMargin: 0
        visible: header.message.length > 0
        type: Kirigami.MessageType.Warning
        text: Helpers.richText(header.message)

        // The built-in close button writes `visible` and ends its binding.
        actions: [
            Kirigami.Action {
                text: qsTr("Dismiss")
                icon.name: "dialog-close"
                displayHint: Kirigami.DisplayHint.IconOnly

                onTriggered: header.messageDismissed()
            }
        ]
    }

    InlineMessage {
        id: guidedMessage

        readonly property var guided: header.app.inputsModel.guided

        objectName: "guidedMessage"
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.largeSpacing
        Layout.bottomMargin: 0
        visible: text.length > 0 && !header.guidedOpen
        type: {
            switch (guidedMessage.guided.state) {
            case "failed":
                return Kirigami.MessageType.Error;
            case "applied":
                return guidedMessage.guided.commit === "failed" ? Kirigami.MessageType.Warning : Kirigami.MessageType.Positive;
            default:
                return Kirigami.MessageType.Information;
            }
        }
        text: Steps.summary(guidedMessage.guided)

        actions: [
            Kirigami.Action {
                objectName: "guidedShow"
                text: qsTr("Show")
                icon.name: "tools-wizard"

                onTriggered: header.guidedRequested()
            },
            Kirigami.Action {
                objectName: "guidedDismiss"
                text: qsTr("Dismiss")
                icon.name: "dialog-close"
                displayHint: Kirigami.DisplayHint.IconOnly
                visible: guidedMessage.guided.state !== "running"

                onTriggered: header.app.inputsModel.guided_dismiss()
            }
        ]
    }

    InlineMessage {
        objectName: "nothingUpdated"
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.largeSpacing
        Layout.bottomMargin: 0
        visible: header.nothingUpdated
        type: Kirigami.MessageType.Information
        text: qsTr("There was nothing to update. flake.lock is as before.")

        actions: [
            Kirigami.Action {
                text: qsTr("Dismiss")
                icon.name: "dialog-close"
                displayHint: Kirigami.DisplayHint.IconOnly

                onTriggered: header.nothingUpdatedDismissed()
            }
        ]
    }

    InlineMessage {
        id: updatedMessage

        readonly property var rebuildModes: header.app.systemModel.capabilities.rebuild

        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.largeSpacing
        Layout.bottomMargin: 0
        visible: header.updated
        type: Kirigami.MessageType.Positive
        text: updatedMessage.rebuildModes.length > 0 ? qsTr("flake.lock was updated. Rebuild to start using the new versions.") : qsTr("flake.lock was updated. Rebuild on the machine this host runs on to use the new versions.")

        actions: [
            Kirigami.Action {
                text: qsTr("Rebuild and Switch")
                icon.name: "run-build-install"
                enabled: !header.busy
                visible: updatedMessage.rebuildModes.includes("switch")

                onTriggered: header.rebuildRequested("switch")
            },
            Kirigami.Action {
                text: qsTr("Build Only")
                icon.name: "run-build"
                enabled: !header.busy
                visible: updatedMessage.rebuildModes.includes("build")

                onTriggered: header.rebuildRequested("build")
            }
        ]
    }

    Controls.Label {
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.smallSpacing
        Layout.leftMargin: Kirigami.Units.largeSpacing
        Layout.rightMargin: Kirigami.Units.largeSpacing
        visible: header.inputCount > 0
        opacity: 0.75
        wrapMode: Text.Wrap
        text: {
            const count = header.inputCount === 1 ? qsTr("1 input") : qsTr("%1 inputs").arg(header.inputCount);

            if (header.checking)
                return qsTr("%1 · checking for updates…").arg(count);

            if (header.updatableCount > 0)
                return qsTr("%1 · %2 can be updated").arg(count).arg(header.updatableCount);

            return count;
        }
    }
}
