pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../components"
import "caches"
import "inputs"
import "pins"
import "../main/helpers.js" as Helpers
import "../main/kinds.js" as Kinds

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property bool cancelsOperation: page.updating
    readonly property var system: page.app.systemModel
    readonly property var inputsModel: page.app.inputsModel
    readonly property var inputs: page.inputsModel.inputs
    readonly property var updatable: page.inputs.filter(input => input.check && input.check.state === "available")
    property bool updating: false
    readonly property bool updated: page.system.lock_updated
    property string message: ""
    property bool nothingUpdated: false
    readonly property bool guidedOpen: page.app.pageStack?.items.some(item => item.isGuided === true) ?? false
    property var expanded: ({})

    function toggle(name: string): void {
        const next = Object.assign({}, page.expanded);
        next[name] = !next[name];
        page.expanded = next;
    }

    function update(names: var): void {
        page.nothingUpdated = false;
        page.message = page.system.update_lock(names);
        page.updating = page.message.length === 0;
    }

    function rebuild(mode: string): void {
        page.nothingUpdated = false;
        page.message = page.system.rebuild(mode);

        if (page.message.length === 0)
            page.app.showSection("log");
    }

    function add(reference: string): void {
        page.openBeside(addPage, {
            reference: reference
        });
    }

    function openBeside(component: Component, properties: var): void {
        const stack = page.app.pageStack;

        Helpers.popTo(stack, page);
        Helpers.push(stack, page.app.createPage(component, properties));
    }

    function showPreview(): void {
        if (!page.inputsModel.previewing)
            page.inputsModel.preview_update();

        page.openBeside(previewPage);
    }

    function showGuided(): void {
        const state = page.inputsModel.guided.state;

        if (["idle", "applied", "put-back"].includes(state))
            page.inputsModel.guided_start_over();

        page.openGuided();
    }

    function openGuided(): void {
        page.openBeside(guidedPage);
    }

    function remove(name: string): void {
        page.inputsModel.plan_input_removal(name);
        page.openBeside(planPage);
    }

    title: qsTr("Inputs")

    actions: [
        Kirigami.Action {
            text: qsTr("Cancel")
            icon.name: "process-stop"
            visible: page.updating
            tooltip: qsTr("Stop the running update (e.g. when a download hangs)")

            onTriggered: page.system.cancel()
        },
        Kirigami.Action {
            text: qsTr("Check for Updates")
            icon.name: "view-refresh"
            displayHint: Kirigami.DisplayHint.KeepVisible
            enabled: !page.inputsModel.checking && !page.system.running
            tooltip: qsTr("Ask each source for its newest revision")

            onTriggered: page.inputsModel.load(true)
        },
        Kirigami.Action {
            text: page.updatable.length > 0 ? qsTr("Update All (%1)").arg(page.updatable.length) : qsTr("Update All")
            icon.name: "system-upgrade"
            displayHint: Kirigami.DisplayHint.KeepVisible
            enabled: !page.system.running && page.inputs.length > 0
            tooltip: qsTr("Update every input to its newest revision (nix flake update)")

            onTriggered: page.update([])
        },
        Kirigami.Action {
            objectName: "previewAction"
            text: qsTr("Preview")
            icon.name: "document-preview"
            displayHint: Kirigami.DisplayHint.AlwaysHide
            enabled: page.inputs.length > 0
            tooltip: qsTr("Show what an update of every input would download, build and change")

            onTriggered: page.showPreview()
        },
        Kirigami.Action {
            objectName: "guidedAction"
            text: qsTr("Guided Update…")
            icon.name: "tools-wizard"
            visible: page.system.capabilities.rebuild.includes("switch")
            enabled: page.inputs.length > 0
            tooltip: qsTr("Update, build, compare, apply and commit, one step after the other")

            onTriggered: page.showGuided()
        },
        Kirigami.Action {
            objectName: "addInputAction"
            text: qsTr("Add Input…")
            icon.name: "list-add"
            enabled: !page.system.running && page.system.target_ready
            tooltip: qsTr("Add another flake to flake.nix and import its modules")

            onTriggered: page.openBeside(addPage)
        },
        CachesAction {
            app: page.app
            displayHint: Kirigami.DisplayHint.AlwaysHide
        }
    ]

    Component.onCompleted: page.inputsModel.load(true)

    Component {
        id: previewPage

        UpdatePreviewPage {
            app: page.app
            busy: page.system.running

            onUpdateRequested: {
                Helpers.popTo(page.app.pageStack, page);
                page.update([]);
            }
        }
    }

    Component {
        id: guidedPage

        GuidedUpdatePage {
            app: page.app
        }
    }

    Component {
        id: addPage

        AddInputPage {
            app: page.app

            onReviewRequested: Helpers.push(page.app.pageStack, page.app.createPage(planPage))
        }
    }

    Component {
        id: planPage

        InputPlanPage {
            id: planned

            app: page.app

            onClosed: {
                const stack = page.app.pageStack;

                if (page.inputsModel.adding.done)
                    Helpers.popTo(stack, page);
                else
                    stack.removePage(planned);

                page.inputsModel.drop_input_plan();
            }
        }
    }

    Connections {
        function onState_changed(): void {
            if (page.updating && !page.system.running) {
                page.updating = false;

                if (page.system.last_result === Kinds.outcomeOk)
                    page.nothingUpdated = !page.system.lock_updated;
                else if (page.system.last_result !== Kinds.outcomeCancelled)
                    page.message = qsTr("The update failed. See the Console for details.");
            }
        }

        target: page.system
    }

    ListView {
        id: list

        model: page.inputs
        spacing: 0

        header: InputsHeader {
            width: ListView.view ? ListView.view.width : 0
            app: page.app
            message: page.message
            updated: page.updated
            guidedOpen: page.guidedOpen
            nothingUpdated: page.nothingUpdated
            busy: page.system.running
            checking: page.inputsModel.checking
            inputCount: page.inputs.length
            updatableCount: page.updatable.length

            onRebuildRequested: mode => page.rebuild(mode)
            onGuidedRequested: page.openGuided()
            onMessageDismissed: page.message = ""
            onNothingUpdatedDismissed: page.nothingUpdated = false
        }
        footer: PinnedSources {
            width: ListView.view ? ListView.view.width : 0
            app: page.app
        }
        delegate: InputRow {
            id: row

            width: ListView.view.width
            app: page.app
            checking: page.inputsModel.checking
            busy: page.system.running
            open: !!page.expanded[row.modelData.name]

            onToggled: page.toggle(row.modelData.name)
            onUpdateRequested: page.update([row.modelData.name])
            onRemoveRequested: page.remove(row.modelData.name)
        }

        NoSystemMessage {
            id: noSystem

            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            app: page.app
        }

        Kirigami.PlaceholderMessage {
            objectName: "inputsPlaceholder"
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count === 0 && !noSystem.visible
            icon.name: page.inputsModel.error.length > 0 ? "data-error" : "package"
            text: page.inputsModel.error.length > 0 ? qsTr("Cannot read flake.lock") : qsTr("No flake inputs")
            explanation: page.inputsModel.error.length > 0 ? Helpers.richText(page.inputsModel.error) : qsTr("This flake has no inputs, or no lock file yet.")
        }
    }
}
