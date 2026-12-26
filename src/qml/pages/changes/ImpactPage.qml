pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property bool cancelsOperation: page.running
    readonly property var changes: page.app.changeModel
    readonly property var system: page.app.systemModel
    readonly property var impact: page.changes.impact
    readonly property bool running: page.impact.state === "running"
    readonly property bool compared: page.impact.state === "compared"
    readonly property bool canApply: Helpers.canApply(page.app)
    property string message: ""

    function check(): void {
        page.message = page.changes.check_impact();
    }

    function apply(mode: string): void {
        if (page.changes.count > 0) {
            page.app.startApply(mode);
            return;
        }

        page.message = page.system.rebuild(mode);

        if (page.message.length === 0)
            page.app.showSection("log");
    }

    title: qsTr("Impact")

    actions: [
        Kirigami.Action {
            objectName: "impactApply"
            text: qsTr("Apply")
            icon.name: "dialog-ok-apply"
            enabled: page.canApply
            visible: page.compared && page.system.capabilities.apply.includes("switch")
            tooltip: qsTr("Save the generated file and switch to the new configuration")

            onTriggered: page.apply("switch")
        },
        Kirigami.Action {
            objectName: "impactGuard"
            text: qsTr("Apply with a Safety Timer")
            icon.name: "chronometer"
            enabled: page.canApply
            visible: page.compared && page.system.capabilities.apply.includes("guard")
            tooltip: qsTr("Switch to the new configuration, and go back unless you confirm within two minutes")

            onTriggered: page.apply("guard")
        },
        Kirigami.Action {
            objectName: "impactAgain"
            text: page.impact.saves_first ? qsTr("Save and Check Impact") : qsTr("Check Impact")
            icon.name: "vcs-diff"
            enabled: page.canApply
            visible: !page.running

            onTriggered: page.check()
        },
        Kirigami.Action {
            objectName: "impactCancel"
            text: qsTr("Cancel")
            icon.name: "process-stop"
            visible: page.running

            onTriggered: page.system.cancel()
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]

    Component.onCompleted: {
        if (!page.running && (!page.compared || page.impact.old))
            page.check();
    }

    ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        LoadingMessage {
            objectName: "impactLoading"
            Layout.fillWidth: true
            Layout.maximumWidth: Kirigami.Units.gridUnit * 40
            Layout.alignment: Qt.AlignHCenter
            Layout.margins: Kirigami.Units.gridUnit * 2
            visible: page.running
            text: {
                switch (page.impact.step) {
                case "build":
                    return qsTr("Building the new system…");
                case "compare":
                    return qsTr("Comparing it with the running system…");
                default:
                    return qsTr("Evaluating the new system…");
                }
            }
            explanation: qsTr("The running system stays as it is. The Console shows the build.")
        }

        ErrorMessage {
            objectName: "impactRefused"
            Layout.fillWidth: true
            problem: page.message
        }

        Kirigami.InlineMessage {
            objectName: "impactOld"
            Layout.fillWidth: true
            visible: page.compared && page.impact.old
            type: Kirigami.MessageType.Warning
            text: qsTr("This result is old. The staged changes, the flake or the system changed since the check.")
        }

        Kirigami.InlineMessage {
            objectName: "impactStopped"
            Layout.fillWidth: true
            visible: page.impact.state === "failed" || page.impact.state === "no-room"
            type: Kirigami.MessageType.Error
            text: page.impact.state === "no-room" ? qsTr("Nothing was built. The downloads need %1, and /nix has %2 free.").arg(Helpers.size(page.impact.report.need)).arg(Helpers.size(page.impact.report.free)) : qsTr("The check failed. See the Console for details.")

            actions: [
                Kirigami.Action {
                    text: qsTr("Show Console")
                    icon.name: "dialog-scripts"

                    onTriggered: page.app.showSection("log")
                }
            ]
        }

        Kirigami.PlaceholderMessage {
            Layout.fillWidth: true
            Layout.maximumWidth: Kirigami.Units.gridUnit * 40
            Layout.alignment: Qt.AlignHCenter
            Layout.margins: Kirigami.Units.gridUnit * 2
            visible: page.impact.state === "none" && page.message.length === 0
            icon.name: "vcs-diff"
            text: qsTr("No check of these changes yet")
        }

        ImpactReport {
            Layout.fillWidth: true
            app: page.app
            impact: page.compared ? page.impact.report.impact : null
            settings: page.compared ? page.impact.report.settings : []
        }
    }
}
