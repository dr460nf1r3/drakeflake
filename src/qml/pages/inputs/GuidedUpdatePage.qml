pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds
import "../changes"
import "steps.js" as Steps

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property bool cancelsOperation: page.running
    readonly property var inputsModel: page.app.inputsModel
    readonly property var guided: page.inputsModel.guided
    readonly property bool busy: page.app.systemModel.running
    readonly property bool running: page.guided.state === "running"
    readonly property bool stopped: page.guided.state === "failed" || page.guided.state === "cancelled"
    readonly property var modes: page.app.systemModel.capabilities.rebuild
    readonly property bool timer: page.modes.includes("guard")
    readonly property bool canApply: page.guided.state === "ready" || (page.stopped && page.guided.step === "apply")
    readonly property bool isGuided: true
    property string message: ""
    readonly property var steps: [
        {
            name: "preview",
            text: qsTr("Preview the update")
        },
        {
            name: "update",
            text: qsTr("Update flake.lock")
        },
        {
            name: "build",
            text: qsTr("Build the new system")
        },
        {
            name: "compare",
            text: qsTr("Compare it with the running system")
        },
        {
            name: "apply",
            text: page.timer ? qsTr("Apply it with the safety timer") : qsTr("Switch to it")
        },
        {
            name: "commit",
            text: qsTr("Commit flake.lock")
        }
    ]

    title: qsTr("Guided Update")

    actions: [
        Kirigami.Action {
            objectName: "guidedStart"
            text: qsTr("Update and Build")
            icon.name: "system-upgrade"
            visible: page.guided.state === "idle" && preview.ready
            enabled: !page.busy && (!preview.nothing || page.guided.can_put_back)
            tooltip: qsTr("Update every input and build the system. The running system stays as it is.")

            onTriggered: page.message = page.inputsModel.guided_start()
        },
        Kirigami.Action {
            objectName: "guidedApply"
            text: page.timer ? qsTr("Apply") : qsTr("Switch")
            icon.name: "run-build-install"
            visible: page.canApply
            enabled: !page.busy

            onTriggered: page.message = page.inputsModel.guided_apply(page.timer ? "guard" : "switch")
        },
        Kirigami.Action {
            objectName: "guidedAgain"
            text: qsTr("Start Over")
            icon.name: "view-refresh"
            visible: page.stopped
            enabled: !page.busy

            onTriggered: {
                page.message = "";
                page.inputsModel.guided_start_over();
            }
        },
        Kirigami.Action {
            objectName: "guidedPutBack"
            text: qsTr("Undo the Update")
            icon.name: "edit-undo"
            visible: !page.running && page.guided.can_put_back
            enabled: !page.busy
            tooltip: qsTr("Put the flake.lock from before the update back")

            onTriggered: page.message = page.inputsModel.guided_put_back()
        },
        Kirigami.Action {
            objectName: "guidedCancel"
            text: qsTr("Cancel")
            icon.name: "process-stop"
            visible: page.running

            onTriggered: page.app.systemModel.cancel()
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: {
                // A finished update was read, so the Inputs page need not tell it again.
                if (["applied", "put-back"].includes(page.guided.state))
                    page.inputsModel.guided_start_over();

                page.app.pageStack.removePage(page);
            }
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        Repeater {
            model: page.steps

            delegate: RowLayout {
                id: step

                required property var modelData
                readonly property string progress: Steps.stateOf(step.modelData.name, page.inputsModel.previewing, page.inputsModel.preview, page.guided)

                objectName: "guidedStep"
                Layout.fillWidth: true
                spacing: Kirigami.Units.largeSpacing

                Item {
                    implicitWidth: Kirigami.Units.iconSizes.small
                    implicitHeight: implicitWidth

                    Controls.BusyIndicator {
                        anchors.fill: parent
                        padding: 0
                        visible: step.progress === "running"
                        running: visible
                    }

                    Kirigami.Icon {
                        anchors.fill: parent
                        visible: step.progress !== "running"
                        opacity: step.progress === "waiting" || step.progress === "skipped" ? 0.4 : 1
                        source: {
                            switch (step.progress) {
                            case "done":
                                return "dialog-ok-apply";
                            case "failed":
                                return "data-error";
                            default:
                                return "chronometer";
                            }
                        }
                    }
                }

                Controls.Label {
                    objectName: "guidedStepText"
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                    font.bold: step.progress === "running"
                    opacity: step.progress === "waiting" || step.progress === "skipped" ? 0.75 : 1
                    text: step.progress === "skipped" ? qsTr("%1 (skipped)").arg(step.modelData.text) : step.modelData.text
                }
            }
        }

        // The newest line of the Console. Its height is always there, so nothing moves when a line comes.
        Controls.Label {
            objectName: "guidedProgress"
            Layout.fillWidth: true
            visible: page.running
            elide: Text.ElideRight
            textFormat: Text.PlainText
            font.family: "monospace"
            opacity: 0.75
            text: page.app.consoleModel?.last_line || " "
        }

        InlineMessage {
            objectName: "guidedStopped"
            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.smallSpacing
            visible: page.stopped || page.message.length > 0 || page.guided.undo_failed
            type: page.guided.state === "cancelled" && page.message.length === 0 && !page.guided.undo_failed ? Kirigami.MessageType.Information : Kirigami.MessageType.Error
            text: {
                if (page.message.length > 0)
                    return Helpers.richText(page.message);

                if (page.guided.undo_failed)
                    return qsTr("flake.lock was not put back. See the Console for details.");

                if (page.guided.stop === Kinds.stopNoRights)
                    return qsTr("No administrator rights were given: the password was cancelled, wrong or too late. The running system is the old one. Apply it again to try once more.");

                if (page.guided.stop === Kinds.stopWentBack)
                    return qsTr("The new system was not kept. The old one runs again.");

                if (page.guided.step === "apply")
                    return page.guided.state === "cancelled" ? qsTr("The switch was cancelled. Parts of the new system can still run. See the Console for details.") : qsTr("The new system could not be applied. See the Console for details.");

                if (page.guided.state === "cancelled")
                    return qsTr("The update was cancelled. The running system is the old one.");

                return qsTr("The update stopped at this step. The running system is the old one. See the Console for details.");
            }

            actions: [
                Kirigami.Action {
                    text: qsTr("Console")
                    icon.name: "dialog-scripts"

                    onTriggered: page.app.showSection("log")
                }
            ]
        }

        InlineMessage {
            objectName: "guidedDone"
            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.smallSpacing
            visible: page.guided.state === "applied" || page.guided.state === "put-back"
            type: page.guided.commit === "failed" ? Kirigami.MessageType.Warning : Kirigami.MessageType.Positive
            text: {
                if (page.guided.state === "put-back")
                    return qsTr("flake.lock is as before the update.");

                const done = Steps.applied(page.guided.commit);
                return page.guided.reboot ? qsTr("%1 Restart the computer to use the new kernel.").arg(done) : done;
            }
        }

        SectionHeading {
            visible: page.guided.state === "ready"
            text: qsTr("Changes to the Running System")
        }

        Controls.Label {
            objectName: "guidedNote"
            Layout.fillWidth: true
            visible: page.guided.state === "ready" && text.length > 0
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: page.guided.note
        }

        ImpactReport {
            Layout.fillWidth: true
            impact: page.guided.impact
        }

        PreviewResult {
            id: preview

            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.largeSpacing
            visible: page.guided.state === "idle"
            app: page.app
            waiting: page.guided.can_put_back
        }
    }
}
