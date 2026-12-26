pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "helpers.js" as Helpers
import "kinds.js" as Kinds
import "operations.js" as Operations
import "sections.js" as Sections

Item {
    id: guard

    required property var app
    readonly property var system: guard.app.systemModel
    readonly property var changes: guard.app.changeModel
    property string wanted: ""
    property string wantedSection: ""
    property bool saving: false
    readonly property int unsaved: guard.changes.count
    readonly property string saveRefusal: {
        if (!guard.changes.ready || !guard.system.target_ready)
            return qsTr("The changes cannot be saved before the target is loaded.");
        if (guard.changes.checks_failed > 0)
            return qsTr("The changes cannot be saved, since a value does not match its option type.");
        return guard.changes.checks_pending > 0 ? qsTr("The changes can be saved once their option types are checked.") : "";
    }
    readonly property string question: guard.unsaved === 1 ? qsTr("%1 has 1 change that is not saved. A draft waits until you switch back.").arg(guard.app.targetsModel?.active ?? "") : qsTr("%1 has %2 changes that are not saved. A draft waits until you switch back.").arg(guard.app.targetsModel?.active ?? "").arg(guard.unsaved)
    readonly property bool overridden: guard.app.targetsModel?.targets.some(target => target.active && !Helpers.isLoadedTarget(target, guard.system)) === true
    property bool switched: false
    property bool settling: false
    readonly property bool pageMissing: guard.settling && guard.system.target_ready && !guard.system.busy && (guard.app.section === "fleet" ? !guard.app.fleetModel.available : !guard.offers(guard.app.section))
    readonly property alias dialog: switchDialog

    function offers(section: string): bool {
        return Sections.offered(section, guard.app.macos, guard.system.capabilities.whole_system);
    }

    function request(name: string): void {
        guard.open(name, "");
    }

    // An empty name keeps the target, an empty section keeps the page.
    function open(name: string, section: string): void {
        if (guard.saving || guard.app.setupOpen)
            return;

        if (name === "" || (name === guard.app.targetsModel.active && !guard.overridden)) {
            if (section !== "" && !guard.offers(section))
                guard.app.showPassiveNotification(qsTr("The loaded target has no page %1.").arg(Sections.title(section)));
            else if (section !== "")
                guard.app.showSection(section);
            return;
        }

        if (guard.system.running) {
            guard.app.showPassiveNotification(qsTr("The target cannot change now. %1").arg(Operations.describe(guard.system.operation).doing));
            return;
        }

        guard.wanted = name;
        guard.wantedSection = section;

        if (guard.unsaved > 0)
            switchDialog.open();
        else
            guard.switchNow();
    }

    function askSpecialisation(name: string): void {
        if (guard.saving || guard.app.setupOpen || !guard.system.capabilities.specialisations)
            return;

        guard.app.showSection("generations");
        guard.app.sectionPages.generations.askSpecialisation(name);
    }

    function switchNow(): bool {
        switchDialog.close();
        const error = guard.app.targetsModel.switch_to(guard.wanted);

        if (error !== "") {
            guard.app.showPassiveNotification(error, "long");
            return false;
        }

        guard.switched = true;

        // The details belong to the flake that was left. A page of the handbook does not.
        if (guard.app.section !== "docs")
            Helpers.popToFirst(guard.app.pageStack);

        if (guard.wantedSection !== "")
            guard.app.showSection(guard.wantedSection);

        return true;
    }

    function saveAndSwitch(): void {
        switchDialog.close();
        guard.system.apply("save");
        guard.saving = guard.system.running;

        if (!guard.saving)
            guard.app.showSection("log");
    }

    function finishSave(): void {
        if (!guard.saving || guard.system.running)
            return;

        if (guard.system.last_result !== Kinds.outcomeOk) {
            guard.saving = false;
            guard.app.showSection("log");
        } else if (guard.unsaved === 0) {
            guard.saving = false;
            guard.switchNow();
        } else {
            // The saved plan was posted before the result, so what is left after this was staged meanwhile.
            Qt.callLater(guard.askAgain);
        }
    }

    function askAgain(): void {
        if (!guard.saving || guard.system.running)
            return;

        guard.saving = false;
        switchDialog.open();
    }

    function discardAndSwitch(): void {
        if (guard.switchNow())
            guard.changes.clear();
    }

    // The saved changes leave the list with a later message than the result of the save.
    onUnsavedChanged: guard.finishSave()
    onPageMissingChanged: {
        if (guard.pageMissing)
            Qt.callLater(guard.app.showSection, "overview");
    }

    Connections {
        // Later, since the model that sends the signal is still busy with it.
        function onOpen_requested(section: string, target: string): void {
            Qt.callLater(guard.open, target, section);
        }

        function onSpecialisation_requested(name: string): void {
            Qt.callLater(guard.askSpecialisation, name);
        }

        target: guard.app.targetsModel
    }

    Connections {
        // Until the new flake loads, the Fleet page still sees whether the old one had a hive.
        function onState_changed(): void {
            guard.settling = guard.settling || (guard.switched && !guard.system.target_ready);
            guard.finishSave();
        }

        target: guard.system
    }

    HitOpener {
        app: guard.app
    }

    Kirigami.PromptDialog {
        id: switchDialog

        title: qsTr("Switch to %1?").arg(guard.wanted)
        subtitle: guard.question + (guard.saveRefusal.length > 0 ? "\n" + guard.saveRefusal : "")
        standardButtons: Kirigami.Dialog.NoButton

        customFooterActions: [
            Kirigami.Action {
                objectName: "switchSave"
                text: qsTr("Save and Switch")
                icon.name: "document-save"
                enabled: guard.saveRefusal.length === 0

                onTriggered: guard.saveAndSwitch()
            },
            Kirigami.Action {
                objectName: "switchKeep"
                text: qsTr("Keep as Draft")
                icon.name: "document-edit"

                onTriggered: guard.switchNow()
            },
            Kirigami.Action {
                objectName: "switchDiscard"
                text: qsTr("Discard")
                icon.name: "edit-delete"

                onTriggered: guard.discardAndSwitch()
            },
            Kirigami.Action {
                text: qsTr("Cancel")
                icon.name: "dialog-cancel"

                onTriggered: switchDialog.close()
            }
        ]
    }
}
