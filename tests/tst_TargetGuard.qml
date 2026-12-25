import QtQuick
import QtTest

import "../src/qml/main"

Item {
    id: root

    width: 600
    height: 400

    QtObject {
        id: fakeSystem

        property bool running: false
        property bool busy: false
        property bool target_ready: true
        property bool refuses: false
        property string operation: ""
        property string last_result: ""
        property var applied: []
        property var capabilities: ({
                specialisations: true
            })

        signal state_changed

        function apply(mode: string): void {
            fakeSystem.applied = fakeSystem.applied.concat([mode]);
            fakeSystem.running = !fakeSystem.refuses;
            fakeSystem.last_result = "";
        }

        function finish(result: string): void {
            fakeSystem.running = false;
            fakeSystem.last_result = result;
            fakeSystem.state_changed();
        }
    }

    QtObject {
        id: fakeChanges

        property int count: 0
        property bool ready: true
        property int checks_pending: 0
        property int checks_failed: 0

        function clear(): void {
            fakeChanges.count = 0;
        }
    }

    QtObject {
        id: fakeStack

        property int depth: 1
        readonly property var items: [null]

        function pop(): void {
            fakeStack.depth = 1;
        }
    }

    FakeTargets {
        id: fakeTargets
    }

    QtObject {
        id: fakeApp

        property QtObject systemModel: fakeSystem
        property QtObject changeModel: fakeChanges
        property QtObject targetsModel: fakeTargets
        property QtObject fleetModel: QtObject {
            property bool available: true
        }
        property QtObject pageStack: fakeStack
        property string section: "options"
        property bool setupOpen: false
        property var notes: []
        property var asked: []
        readonly property var sectionPages: ({
                generations: {
                    askSpecialisation: name => {
                        fakeApp.asked = fakeApp.asked.concat([name]);
                    }
                }
            })

        function showPassiveNotification(text: string): void {
            fakeApp.notes = fakeApp.notes.concat([text]);
        }

        function showSection(name: string): void {
            fakeApp.section = name;
        }
    }

    Component {
        id: guardComponent

        TargetGuard {
            app: fakeApp
            anchors.fill: parent
        }
    }

    TestCase {
        function init(): void {
            fakeSystem.running = false;
            fakeSystem.busy = false;
            fakeSystem.target_ready = true;
            fakeSystem.refuses = false;
            fakeSystem.operation = "";
            fakeSystem.last_result = "";
            fakeSystem.applied = [];
            fakeChanges.count = 0;
            fakeChanges.ready = true;
            fakeChanges.checks_pending = 0;
            fakeChanges.checks_failed = 0;
            fakeStack.depth = 1;
            fakeTargets.calls = [];
            fakeTargets.refusal = "";
            fakeApp.fleetModel.available = true;
            fakeApp.section = "options";
            fakeApp.notes = [];
            fakeApp.asked = [];
            fakeSystem.capabilities = {
                specialisations: true
            };
        }

        function opened(): var {
            return createTemporaryObject(guardComponent, root);
        }

        function asked(): var {
            fakeChanges.count = 2;
            const guard = opened();
            guard.request("Servers");
            tryCompare(guard.dialog, "visible", true);
            compare(fakeTargets.calls, []);
            return guard;
        }

        function test_withoutChangesItSwitchesAndLeavesTheDetails(): void {
            fakeStack.depth = 2;
            opened().request("Servers");
            compare(fakeTargets.calls, ["switch Servers"]);
            compare(fakeStack.depth, 1);
            compare(fakeApp.section, "options");
        }

        function test_theHandbookStaysOpen(): void {
            fakeApp.section = "docs";
            fakeStack.depth = 2;
            opened().request("Servers");
            compare(fakeStack.depth, 2);
        }

        function test_theTrayOpensTheDialogOfASpecialisation(): void {
            const guard = opened();
            fakeTargets.specialisation_requested("gaming");
            tryCompare(fakeApp, "section", "generations");
            compare(fakeApp.asked, ["gaming"]);
            compare(fakeTargets.calls, []);

            fakeSystem.capabilities = {
                specialisations: false
            };
            guard.askSpecialisation("gaming");
            compare(fakeApp.asked, ["gaming"]);
        }

        function test_theLoadedTargetIsNotLoadedAgain(): void {
            opened().request("Personal");
            compare(fakeTargets.calls, []);
        }

        function test_theSetupKeepsItsTarget(): void {
            fakeApp.setupOpen = true;
            opened().request("Servers");
            fakeApp.setupOpen = false;
            compare(fakeTargets.calls, []);
        }

        function test_aRunningOperationRefusesAndIsNamed(): void {
            fakeSystem.running = true;
            fakeSystem.operation = "rebuild";
            opened().request("Servers");
            compare(fakeTargets.calls, []);
            verify(fakeApp.notes[0].includes("Rebuilding the system"), fakeApp.notes[0]);
        }

        function test_aRefusedSwitchKeepsTheDetails(): void {
            fakeStack.depth = 2;
            fakeTargets.refusal = "The flake path is empty.";
            opened().request("Servers");
            compare(fakeApp.notes, ["The flake path is empty."]);
            compare(fakeStack.depth, 2);
        }

        function test_aDraftIsKept(): void {
            const guard = asked();
            guard.switchNow();
            compare(fakeTargets.calls, ["switch Servers"]);
            compare(fakeChanges.count, 2);
            tryCompare(guard.dialog, "visible", false);
        }

        function test_discardDropsTheChanges(): void {
            asked().discardAndSwitch();
            compare(fakeChanges.count, 0);
            compare(fakeTargets.calls, ["switch Servers"]);
        }

        function test_saveSwitchesOnceTheChangesAreGone(): void {
            const guard = asked();
            guard.saveAndSwitch();
            compare(fakeSystem.applied, ["save"]);
            compare(fakeTargets.calls, []);
            fakeSystem.finish("ok");
            compare(fakeTargets.calls, []);
            fakeChanges.count = 0;
            compare(fakeTargets.calls, ["switch Servers"]);
            verify(!guard.saving);
        }

        function test_aRefusedSwitchDiscardsNothing(): void {
            fakeTargets.refusal = "Another operation is still running";
            asked().discardAndSwitch();
            compare(fakeChanges.count, 2);
        }

        function test_aChangeStagedDuringTheSaveAsksAgain(): void {
            const guard = asked();
            guard.saveAndSwitch();
            tryCompare(guard.dialog, "visible", false);
            fakeChanges.count = 1;
            fakeSystem.finish("ok");
            tryCompare(guard, "saving", false);
            tryCompare(guard.dialog, "visible", true);
            fakeChanges.count = 0;
            compare(fakeTargets.calls, []);
        }

        function test_onlyCheckedChangesCanBeSaved(): void {
            const guard = asked();
            const save = guard.dialog.customFooterActions[0];
            verify(save.enabled);

            for (const [name, value] of [["checks_failed", 1], ["checks_pending", 1], ["ready", false]]) {
                const before = fakeChanges[name];
                fakeChanges[name] = value;
                verify(!save.enabled, name);
                verify(guard.dialog.subtitle.includes("The changes can"), guard.dialog.subtitle);
                fakeChanges[name] = before;
            }
        }

        function test_aFailedSaveStaysAndShowsTheConsole(): void {
            const guard = asked();
            guard.saveAndSwitch();
            fakeSystem.finish("failed");
            compare(fakeApp.section, "log");
            verify(!guard.saving);
            fakeChanges.count = 0;
            compare(fakeTargets.calls, []);
        }

        function test_aRefusedSaveShowsTheConsole(): void {
            fakeSystem.refuses = true;
            const guard = asked();
            guard.saveAndSwitch();
            compare(fakeApp.section, "log");
            verify(!guard.saving);
        }

        function test_theFleetPageClosesWithoutAHive(): void {
            fakeApp.section = "fleet";
            opened().request("Servers");
            fakeSystem.target_ready = false;
            fakeSystem.state_changed();
            fakeApp.fleetModel.available = false;
            compare(fakeApp.section, "fleet");
            fakeSystem.busy = true;
            fakeSystem.target_ready = true;
            compare(fakeApp.section, "fleet");
            fakeSystem.busy = false;
            tryCompare(fakeApp, "section", "overview");
        }

        function test_theTrayOpensAPageOfTheLoadedTarget(): void {
            const guard = opened();
            fakeTargets.open_requested("cleanup", "");
            tryCompare(fakeApp, "section", "cleanup");
            fakeTargets.open_requested("inputs", "Personal");
            tryCompare(fakeApp, "section", "inputs");
            guard.open("", "");
            compare(fakeApp.section, "inputs");
            compare(fakeTargets.calls, []);
        }

        function test_aPageOfAWholeSystemStaysClosedForAHome(): void {
            const guard = opened();
            fakeSystem.capabilities = {
                specialisations: false,
                whole_system: false
            };
            guard.open("", "caches");
            compare(fakeApp.section, "options");
            compare(fakeApp.notes.length, 1);
            guard.open("", "inputs");
            compare(fakeApp.section, "inputs");
        }

        function test_aPageOfAWholeSystemClosesAfterASwitchToAHome(): void {
            fakeSystem.capabilities = {
                specialisations: true,
                whole_system: true
            };
            opened().open("Servers", "impermanence");
            compare(fakeApp.section, "impermanence");
            fakeSystem.target_ready = false;
            fakeSystem.state_changed();
            fakeSystem.capabilities = {
                specialisations: false,
                whole_system: false
            };
            fakeSystem.target_ready = true;
            tryCompare(fakeApp, "section", "overview");
        }

        function test_theTrayAsksBeforeItOpensAnotherTarget(): void {
            fakeChanges.count = 1;
            const guard = opened();
            fakeTargets.open_requested("inputs", "Servers");
            tryCompare(guard.dialog, "visible", true);
            compare(fakeApp.section, "options");
            compare(fakeTargets.calls, []);
            guard.switchNow();
            compare(fakeTargets.calls, ["switch Servers"]);
            compare(fakeApp.section, "inputs");
        }

        function test_theSetupIgnoresTheTray(): void {
            fakeApp.setupOpen = true;
            opened().open("Servers", "inputs");
            fakeApp.setupOpen = false;
            compare(fakeApp.section, "options");
            compare(fakeTargets.calls, []);
        }

        function test_theFleetPageWaitsForTheHiveOfTheNewTarget(): void {
            fakeApp.fleetModel.available = false;
            opened().open("Servers", "fleet");
            wait(0);
            compare(fakeApp.section, "fleet");
            fakeSystem.busy = true;
            fakeSystem.target_ready = false;
            fakeSystem.state_changed();
            fakeApp.fleetModel.available = true;
            fakeSystem.target_ready = true;
            fakeSystem.busy = false;
            wait(0);
            compare(fakeApp.section, "fleet");
        }

        name: "TargetGuard"
        when: windowShown
    }
}
