import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/pages/settings"

Item {
    id: root

    width: 1000
    height: 700

    FakeTargets {
        id: fakeTargets
    }

    TargetsSection {
        id: section

        property var asked: []

        loadedFlake: fakeTargets.targets.find(target => target.active).flake
        loadedHost: fakeTargets.targets.find(target => target.active).host
        width: 900
        labelColumnWidth: 120
        targets: fakeTargets
        setupModel: null
        defaultFlake: "/etc/nix-darwin"

        onSwitchRequested: name => section.asked = section.asked.concat([name])
    }

    TestCase {
        function init(): void {
            fakeTargets.calls = [];
            fakeTargets.refusal = "";
            section.error = "";
            section.asked = [];
        }

        function cleanup(): void {
            section.sheet.close();
            section.removeDialog.close();
            tryCompare(section.sheet, "visible", false);
            tryCompare(section.removeDialog, "visible", false);
        }

        function test_theExampleFolderFitsThePlatform(): void {
            section.sheet.showNew();
            compare(field("targetFlake").placeholderText, "/etc/nix-darwin");
        }

        function rows(): var {
            const found = [];
            const walk = item => {
                if (item.objectName === "targetRow")
                    found.push(item);
                for (const child of item.children)
                    walk(child);
            };
            walk(section);
            return found;
        }

        function field(name: string): var {
            return findChild(section.sheet.contentItem, name);
        }

        function type(name: string, text: string): void {
            const target = field(name);
            target.forceActiveFocus();
            target.selectAll();
            for (const letter of text)
                keyClick(letter);
        }

        function test_theLoadedTargetCannotBeOpenedOrRemoved(): void {
            const [loaded, other] = rows();
            compare(rows().length, 2);
            verify(!findChild(loaded, "targetOpen").enabled);
            verify(!findChild(loaded, "targetRemove").enabled);
            verify(!findChild(loaded, "targetUp").enabled);
            verify(findChild(loaded, "targetDown").enabled);
            mouseClick(findChild(other, "targetOpen"));
            compare(section.asked, ["Servers"]);
        }

        function test_aSelectedTargetIsLoadedOnlyWithItsFlake(): void {
            const [selected, other] = rows();
            compare(findChild(selected, "targetState").text, "loaded");
            verify(!findChild(other, "targetState").visible);

            const flake = section.loadedFlake;
            section.loadedFlake = "/somewhere/else";
            compare(findChild(selected, "targetState").text, "selected, not loaded");
            section.loadedFlake = flake;
            compare(findChild(selected, "targetState").text, "loaded");
        }

        function test_aNarrowWindowPutsTheControlsBelowTheName(): void {
            const flake = section.loadedFlake;
            section.loadedFlake = "/somewhere/else";
            section.width = 21 * Kirigami.Units.gridUnit;
            const [selected] = rows();
            const end = name => findChild(selected, name).mapToItem(section, findChild(selected, name).width, 0).x;
            tryVerify(() => end("targetRemove") <= section.width, 1000, "the row ends beyond " + section.width);
            verify(end("targetState") <= section.width);
            section.width = 900;
            tryVerify(() => findChild(selected, "targetTray").mapToItem(selected, 0, 0).x > end("targetState"));
            section.loadedFlake = flake;
        }

        function test_theOrderAndTheTrayAreStored(): void {
            const other = rows()[1];
            mouseClick(findChild(other, "targetUp"));
            mouseClick(findChild(other, "targetTray"));
            compare(fakeTargets.calls, ["up Servers", "tray Servers true"]);
        }

        function test_removingAsksFirst(): void {
            mouseClick(findChild(rows()[1], "targetRemove"));
            tryCompare(section.removeDialog, "visible", true);
            compare(fakeTargets.calls, []);
            fakeTargets.refusal = "gone already";
            section.removeDialog.customFooterActions[0].trigger();
            compare(fakeTargets.calls, ["remove Servers"]);
            compare(findChild(section, "targetsError").problem, "gone already");
        }

        function test_theNameFollowsTheFlakeUntilTyped(): void {
            mouseClick(findChild(section, "targetAdd"));
            tryCompare(section.sheet, "opened", true);
            verify(!section.sheet.ready);
            tryVerify(() => section.sheet.contentItem.implicitContentHeight > 4 * field("targetName").height);
            type("targetFlake", "/srv/lab");
            compare(field("targetName").text, "lab");
            type("targetName", "Mine");
            type("targetFlake", "/srv/other");
            compare(field("targetName").text, "Mine");
            section.sheet.submit();
            compare(fakeTargets.calls, [
                {
                    name: "Mine",
                    flake: "/srv/other",
                    host: "",
                    managed: ""
                }
            ]);
            tryCompare(section.sheet, "visible", false);
        }

        function test_aRefusedEditKeepsTheSheetOpen(): void {
            fakeTargets.refusal = "The name is taken.";
            mouseClick(findChild(rows()[1], "targetEdit"));
            tryCompare(section.sheet, "opened", true);
            verify(field("targetFlake").enabled);
            section.sheet.submit();
            compare(fakeTargets.calls[0][0], "Servers");
            compare(field("targetError").problem, "The name is taken.");
            verify(section.sheet.visible);
        }

        function test_onlyTheNameOfTheLoadedTargetChangesHere(): void {
            mouseClick(findChild(rows()[0], "targetEdit"));
            tryCompare(section.sheet, "opened", true);
            verify(field("targetName").enabled);
            for (const name of ["targetFlake", "targetHost", "targetOutput"])
                verify(!field(name).enabled, name);
            verify(field("targetLoadedHint").visible);
        }

        name: "TargetsSection"
        when: windowShown
    }
}
