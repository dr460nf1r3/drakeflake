import QtQuick
import QtTest

import "../src/qml/pages/fleet"

Item {
    id: root

    readonly property string target: "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-test"

    width: 1100
    height: 900

    FakeModel {
        id: fakeFleet

        property bool deploying: false
        property bool loading: false
        property var bootstrap: ({})
        property var rollback: fakeFleet.like("rollback", {
            node: "",
            running: false,
            result: "",
            detail: ""
        })
        property string refusal: ""
        property var calls: []

        function roll_back(name: string, target: string): string {
            fakeFleet.calls = fakeFleet.calls.concat([
                {
                    name: name,
                    target: target
                }
            ]);
            return fakeFleet.refusal;
        }

        of: "FleetModel"
        helpers: ["refusal", "calls"]
    }

    Component {
        id: sheetComponent

        RollbackSheet {
            fleet: fakeFleet
        }
    }

    TestCase {
        function init(): void {
            fakeFleet.deploying = false;
            fakeFleet.loading = false;
            fakeFleet.bootstrap = {};
            fakeFleet.rollback = {
                node: "",
                running: false,
                result: "",
                detail: ""
            };
            fakeFleet.refusal = "";
            fakeFleet.calls = [];
        }

        function opened(node: string, goal: string): var {
            const sheet = createTemporaryObject(sheetComponent, root);
            sheet.show(node, {
                target: root.target,
                goal: goal,
                recorded_at: 1766300000
            });
            tryCompare(sheet, "opened", true);
            return sheet;
        }

        function confirm(sheet: var): var {
            return sheet.customFooterActions.find(each => each.objectName === "rollbackConfirm");
        }

        function test_theSheetNamesTheNodeTheSystemAndTheTime(): void {
            const sheet = opened("alpha", "switch");

            compare(sheet.title, "Roll Back");
            compare(findChild(sheet.contentItem, "rollbackNode").text, "Node: alpha");
            compare(findChild(sheet.contentItem, "rollbackTarget").text, root.target);
            verify(findChild(sheet.contentItem, "rollbackRecorded").text.indexOf("before the deploy") > 0);
            verify(findChild(sheet.contentItem, "rollbackGoal").text.indexOf("activates it now") > 0);
            verify(confirm(sheet).enabled);
        }

        function test_eachGoalSaysWhatTheRollBackDoes(): void {
            verify(findChild(opened("alpha", "boot").contentItem, "rollbackGoal").text.indexOf("after the next reboot") > 0);
            verify(findChild(opened("alpha", "test").contentItem, "rollbackGoal").text.indexOf("boot default stays") > 0);
        }

        function test_enterDoesNotRollBack(): void {
            const sheet = opened("alpha", "switch");

            keyClick(Qt.Key_Return);
            keyClick(Qt.Key_Enter);
            compare(fakeFleet.calls.length, 0);
        }

        function test_confirmSendsTheShownSystemAndARefusalKeepsTheSheet(): void {
            fakeFleet.refusal = "The roll back record of alpha changed.";
            const sheet = opened("alpha", "switch");

            confirm(sheet).trigger();
            compare(fakeFleet.calls, [
                {
                    name: "alpha",
                    target: root.target
                }
            ]);
            verify(sheet.opened);
            compare(findChild(sheet.contentItem, "rollbackProblem").problem, "The roll back record of alpha changed.");

            fakeFleet.refusal = "";
            confirm(sheet).trigger();
            tryCompare(sheet, "opened", false);
        }

        function test_noRollBackWhileAFleetOperationRuns(): void {
            const sheet = opened("alpha", "switch");

            fakeFleet.deploying = true;
            verify(!confirm(sheet).enabled);
            fakeFleet.deploying = false;
            fakeFleet.rollback = {
                node: "beta",
                running: true,
                result: "",
                detail: ""
            };
            verify(!confirm(sheet).enabled);
        }

        function test_noRollBackDuringAnInstallOrAReadOfTheHive(): void {
            const sheet = opened("alpha", "switch");

            fakeFleet.bootstrap = {
                running: true
            };
            verify(!confirm(sheet).enabled);
            fakeFleet.bootstrap = {};
            verify(confirm(sheet).enabled);
            fakeFleet.loading = true;
            verify(!confirm(sheet).enabled);
        }

        function test_hiveTextStaysPlain(): void {
            const sheet = opened("<b>x</b>", "switch");
            const name = findChild(sheet.contentItem, "rollbackNode");

            compare(name.textFormat, Text.PlainText);
            compare(name.text, "Node: <b>x</b>");
        }

        function test_aRecordOfAnEarlierDeployIsNamed(): void {
            verify(!findChild(opened("alpha", "switch").contentItem, "rollbackEarlier").visible);

            const sheet = createTemporaryObject(sheetComponent, root);
            sheet.show("beta", {
                target: root.target,
                goal: "switch",
                recorded_at: 1766300000,
                earlier: true
            });
            tryCompare(sheet, "opened", true);
            const note = findChild(sheet.contentItem, "rollbackEarlier");
            verify(note.visible);
            verify(note.text.indexOf("earlier deploy") > 0);
        }

        name: "RollbackSheet"
        when: windowShown
    }
}
