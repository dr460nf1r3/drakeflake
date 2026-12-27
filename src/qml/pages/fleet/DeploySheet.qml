pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

import "../../main/helpers.js" as Helpers

Kirigami.Dialog {
    id: sheet

    required property var fleet
    // The checked rows. Empty means every node.
    property var names: []
    // Offline nodes that a deploy of the whole hive leaves out.
    property var skipped: []
    property string refusal: ""
    property var draft: ({})
    // A null resets the node. The model fills in the remembered options of every other node.
    property var nodeOptions: ({})
    // Whether the options differ from the ones the sheet opened with, so closing it remembers them.
    property bool edited: false
    // The model then leaves out what a node remembers about its activation, and remembers nothing.
    property bool nextBoot: false
    // Asked only while the sheet is open, so a closed sheet costs nothing.
    readonly property var plan: {
        // Every model property shares one notify signal, so this asks again after any change of the model.
        void sheet.fleet.loading;
        return sheet.visible ? sheet.fleet.deploy_plan(sheet.names, sheet.draft, sheet.nodeOptions) : ({});
    }
    readonly property var nodes: sheet.plan.nodes || []
    readonly property var leftOut: sheet.plan.left_out || []
    readonly property var nodeEntries: sheet.plan.node_options || []
    readonly property int runs: sheet.plan.runs || 0
    readonly property var waves: sheet.plan.waves || []
    readonly property var guarded: sheet.plan.guarded || []
    readonly property int unsaved: sheet.plan.unsaved || 0
    // A build never contacts the nodes.
    readonly property var offline: sheet.draft.goal === "build" ? [] : sheet.nodes.filter(name => sheet.fleet.nodes.some(node => node.name === name && node.reach === "offline"))
    readonly property var rebooting: sheet.nodeEntries.filter(entry => entry.reboots).map(entry => entry.name)
    readonly property string problem: sheet.refusal.length > 0 ? sheet.refusal : sheet.plan.error || ""
    readonly property bool reviewing: (sheet.fleet.review || {}).running === true
    readonly property bool ready: sheet.nodes.length > 0 && sheet.unsaved === 0 && (sheet.plan.error || "").length === 0 && (sheet.plan.command || "").length > 0 && sheet.fleet.deploying !== true && sheet.fleet.loading !== true && !sheet.reviewing

    function show(names: var): void {
        const all = sheet.fleet.nodes;
        const deployable = names.length === 0 ? all.filter(node => node.deployable === true) : [];
        const offline = deployable.filter(node => node.reach === "offline").map(node => node.name);
        sheet.skipped = offline.length < deployable.length ? offline : [];
        sheet.names = sheet.skipped.length > 0 ? all.map(node => node.name).filter(name => !offline.includes(name)) : names;
        sheet.refusal = "";
        sheet.nodeOptions = {};
        nodeList.editing = {};
        sheet.edited = false;
        sheet.nextBoot = false;
        options.value = sheet.fleet.deploy_defaults();
        sheet.draft = sheet.sent();
        sheet.fleet.clear_review();
        sheet.open();
    }

    function showForNextBoot(names: var): void {
        sheet.show(names);
        sheet.nextBoot = true;
        options.set("reboot", false);
        options.set("goal", "boot");

        // The user changed nothing yet, so closing the sheet remembers nothing.
        sheet.edited = false;
    }

    function sent(): var {
        return Object.assign(options.sent(), {
            next_boot: sheet.nextBoot
        });
    }

    function review(): void {
        if (sheet.reviewing) {
            sheet.fleet.cancel_review();
            return;
        }
        sheet.refusal = sheet.fleet.review_deploy(sheet.names, sheet.sent(), sheet.nodeOptions, unitsBox.checked);
    }

    function reason(word: string): string {
        switch (word) {
        case "does_not_evaluate":
            return qsTr("does not evaluate");
        case "this_machine":
            return qsTr("this machine, use Apply");
        case "local_only":
            return qsTr("no target host");
        case "unsafe_name":
            return qsTr("name colmena cannot select");
        default:
            return word;
        }
    }

    function setNode(name: string, chosen: var): void {
        const next = Object.assign({}, sheet.nodeOptions);
        next[name] = chosen;
        sheet.nodeOptions = next;
        sheet.refusal = "";
        sheet.edited = true;
    }

    function confirm(): void {
        sheet.refusal = sheet.fleet.deploy(sheet.names, sheet.sent(), sheet.nodeOptions);
        if (sheet.refusal.length === 0) {
            // A started deploy has remembered the options already.
            sheet.edited = false;
            sheet.close();
        }
    }

    objectName: "deploySheet"
    title: qsTr("Deploy")
    preferredWidth: Kirigami.Units.gridUnit * 40
    // Room for what the options add, so the sheet does not jump while they are set.
    preferredHeight: Kirigami.Units.gridUnit * 28
    // Kirigami.Dialog has no padding of its own. The same inset as the content of a PromptDialog.
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    // No button is the default, so Enter in a field never starts a deploy.
    customFooterActions: [
        Kirigami.Action {
            id: confirmAction

            objectName: "deployConfirm"
            text: sheet.nodes.length === 1 ? qsTr("Deploy 1 Node") : qsTr("Deploy %1 Nodes").arg(sheet.nodes.length)
            icon.name: "system-run"
            enabled: sheet.ready

            onTriggered: sheet.confirm()
        },
        Kirigami.Action {
            objectName: "deployReview"
            text: sheet.reviewing ? qsTr("Stop the Review") : qsTr("Review Changes")
            icon.name: sheet.reviewing ? "process-stop" : "document-preview"
            // Uploading keys builds nothing to review.
            enabled: sheet.reviewing || (sheet.ready && sheet.nodeEntries.some(entry => !entry.keys_only))
            tooltip: qsTr("Build the nodes without deploying, list what the deploy would change and check the space on each")

            onTriggered: sheet.review()
        },
        Kirigami.Action {
            objectName: "deployCancel"
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: sheet.close()
        }
    ]

    onOpened: (sheet.customFooterButton(confirmAction) as Controls.Button).highlighted = true
    onAboutToHide: {
        // A review belongs to the sheet that asked for it.
        sheet.fleet.cancel_review();
        if (sheet.edited)
            sheet.fleet.remember_deploy(sheet.names, sheet.sent(), sheet.nodeOptions);
        sheet.edited = false;
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        InlineMessage {
            objectName: "deployUnsaved"
            Layout.fillWidth: true
            visible: sheet.unsaved > 0
            type: Kirigami.MessageType.Warning
            text: sheet.unsaved === 1 ? qsTr("There is 1 unsaved change. colmena deploys the flake as it is on disk, so save or discard it first.") : qsTr("There are %1 unsaved changes. colmena deploys the flake as it is on disk, so save or discard them first.").arg(sheet.unsaved)
        }

        Controls.Label {
            objectName: "deployNodes"
            Layout.fillWidth: true
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: sheet.nodes.length > 0 ? qsTr("Deploys to: %1").arg(sheet.nodes.join(", ")) : qsTr("No selected node can be deployed.")
            font.bold: true
        }

        InlineMessage {
            objectName: "deployOffline"
            Layout.fillWidth: true
            visible: sheet.offline.length > 0
            type: Kirigami.MessageType.Warning
            text: Helpers.richText(qsTr("Offline at the last check: %1. The deploy fails on a node that is still offline.").arg(sheet.offline.join(", ")))
        }

        Controls.Label {
            objectName: "deploySkipped"
            Layout.fillWidth: true
            visible: sheet.skipped.length > 0
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            opacity: 0.75
            text: qsTr("Left out, offline at the last check: %1. Check the box of a node to deploy it anyway.").arg(sheet.skipped.join(", "))
        }

        Repeater {
            model: sheet.leftOut

            delegate: Controls.Label {
                required property var modelData

                objectName: "deployLeftOut_" + modelData.name
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                opacity: 0.75
                text: qsTr("Left out: %1 (%2)").arg(modelData.name).arg(sheet.reason(modelData.reason))
            }
        }

        DeployOptions {
            id: options

            fleet: sheet.fleet
            Layout.fillWidth: true
            nodeNames: sheet.nodes

            onEdited: {
                sheet.refusal = "";
                sheet.edited = true;
                sheet.draft = sheet.sent();
            }
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: sheet.nodeEntries.length > 0
            wrapMode: Text.Wrap
            text: qsTr("Each node uses the options above unless it has its own:")
            opacity: 0.75
        }

        NodeDeployOptions {
            id: nodeList

            objectName: "deployNodeOptions"
            fleet: sheet.fleet
            Layout.fillWidth: true
            entries: sheet.nodeEntries

            onOptionsChosen: (name, chosen) => sheet.setNode(name, chosen)
            onResetChosen: name => sheet.setNode(name, null)
        }

        Controls.Label {
            objectName: "deployWaves"
            Layout.fillWidth: true
            visible: sheet.waves.length > 1
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: qsTr("Waves: %1. A wave starts only when every node of the one before is healthy.").arg(sheet.waves.map(wave => wave.join(", ")).join(" → "))
        }

        Controls.Label {
            objectName: "deployGuarded"
            Layout.fillWidth: true
            visible: sheet.draft.safety_timer === true && sheet.nodes.length > 0
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: sheet.guarded.length > 0 ? qsTr("Safety timer: %1. DrakeFlake activates the new system itself after the commands below, and a node that is not healthy or not reachable afterwards goes back to its previous system by itself.").arg(sheet.guarded.join(", ")) : qsTr("The safety timer works only with the goal Switch and without a reboot, so no node uses it.")
        }

        Controls.Label {
            objectName: "deployRuns"
            Layout.fillWidth: true
            visible: sheet.runs > Math.max(1, sheet.waves.length)
            wrapMode: Text.Wrap
            text: sheet.waves.length > 1 ? qsTr("Runs colmena %1 times, once for each wave and set of node options. When a run fails, the later runs do not start.").arg(sheet.runs) : qsTr("Runs colmena %1 times, once for each set of node options. When a run fails, the later runs do not start.").arg(sheet.runs)
        }

        InlineMessage {
            objectName: "deployRebootWarning"
            Layout.fillWidth: true
            visible: sheet.rebooting.length > 0
            type: Kirigami.MessageType.Warning
            text: Helpers.richText(qsTr("Reboots after the deploy: %1. A node is down until it has booted again, and one that does not come back needs someone at its console. colmena waits for each reboot, and the health check afterwards waits up to twice its usual time.").arg(sheet.rebooting.join(", ")))
        }

        Controls.Label {
            Layout.fillWidth: true
            text: qsTr("Command:")
            opacity: 0.75
        }

        Controls.TextArea {
            objectName: "deployCommand"
            Layout.fillWidth: true
            readOnly: true
            textFormat: TextEdit.PlainText
            wrapMode: TextEdit.WrapAnywhere
            text: sheet.plan.command || ""
            font.family: Kirigami.Theme.fixedWidthFont.family
            Accessible.name: qsTr("Command that runs")
        }

        CheckBox {
            id: unitsBox

            objectName: "deployReviewUnits"
            Layout.fillWidth: true
            text: qsTr("Review also lists the units that restart, and copies the systems to the nodes for it")
            checked: true
            enabled: !sheet.reviewing
        }

        DeployReview {
            objectName: "deployReviewList"
            Layout.fillWidth: true
            found: sheet.fleet.review || ({})
            command: sheet.plan.command || ""
        }

        ErrorMessage {
            objectName: "deployProblem"
            Layout.fillWidth: true
            problem: sheet.problem
        }

        Controls.Label {
            objectName: "deployCancelWarning"
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: qsTr("Once it runs, Cancel on the Console page stops colmena. A node that was activating at that moment can be left half switched. Before a switch, boot or test, DrakeFlake records what each node runs, and Roll Back on its row returns it to that system.")
        }
    }
}
