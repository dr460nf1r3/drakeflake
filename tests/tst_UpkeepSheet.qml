import QtQuick
import QtTest

import "../src/qml/pages/fleet"

Item {
    id: root

    width: 900
    height: 700

    FakeModel {
        id: fakeFleet

        property bool loading: false
        property string refusal: ""
        property var asked: []

        function maintain(names: var, chore: string, number: int): string {
            fakeFleet.asked = [names.join(), chore, number];
            return fakeFleet.refusal;
        }

        of: "FleetModel"
        helpers: ["refusal", "asked"]
    }

    Component {
        id: sheetComponent

        UpkeepSheet {
            fleet: fakeFleet
        }
    }

    TestCase {
        function open(chore: string, nodes: var): var {
            const sheet = createTemporaryObject(sheetComponent, root);
            sheet.show(chore, nodes);
            tryCompare(sheet, "opened", true);
            return sheet;
        }

        function init(): void {
            fakeFleet.refusal = "";
            fakeFleet.asked = [];
        }

        function test_aRestartSendsTheGroupSize(): void {
            const sheet = open("restart", [
                {
                    name: "alpha",
                    test_live: "yes"
                },
                {
                    name: "beta",
                    test_live: "no"
                }
            ]);
            const warning = findChild(sheet.contentItem, "upkeepTesting");
            verify(warning.visible);
            verify(warning.text.includes("alpha") && !warning.text.includes("beta"), warning.text);

            findChild(sheet.contentItem, "upkeepAtOnce").value = 2;
            sheet.customFooterActions[0].trigger();
            compare(fakeFleet.asked, ["alpha,beta", "restart", 2]);
            tryCompare(sheet, "opened", false);
        }

        // A button takes no focus on macOS, so the click does not end the editing.
        function test_aTypedNumberCountsWithoutEnter(): void {
            const sheet = open("collect", [
                {
                    name: "alpha"
                }
            ]);
            const days = findChild(sheet.contentItem, "upkeepKeepDays").contentItem;
            days.forceActiveFocus();
            days.selectAll();
            keyClick(Qt.Key_9);
            keyClick(Qt.Key_0);

            sheet.customFooterActions[0].trigger();
            compare(fakeFleet.asked, ["alpha", "collect", 90]);
        }

        function test_aNodeNameIsNoMarkup(): void {
            const sheet = open("restart", [
                {
                    name: "alpha<b>",
                    test_live: "yes"
                }
            ]);
            verify(findChild(sheet.contentItem, "upkeepTesting").text.includes("alpha&lt;b&gt;"));
        }

        function test_aRefusalKeepsTheSheetOpen(): void {
            fakeFleet.refusal = "busy";
            const sheet = open("collect", [
                {
                    name: "alpha",
                    test_live: "yes"
                }
            ]);
            verify(!findChild(sheet.contentItem, "upkeepTesting").visible, "a collection ends no test deploy");
            sheet.customFooterActions[0].trigger();
            compare(fakeFleet.asked, ["alpha", "collect", 30]);
            verify(sheet.opened);
            verify(findChild(sheet.contentItem, "upkeepProblem").visible);
        }

        function test_withoutNodesNothingStarts(): void {
            const sheet = open("restart", []);
            verify(!sheet.customFooterActions[0].enabled);
        }

        name: "UpkeepSheet"
        when: windowShown
    }
}
