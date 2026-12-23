import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    property var opened: []

    width: 800
    height: 600

    QtObject {
        id: fakeUpgrade

        property bool checking: false
        property string next_release: ""
        property string basis: ""
        property var rows: []
        property string error: ""
        property var checks: []
        property int cancels: 0

        function load(): void {
        }

        function check(basis: string): void {
            fakeUpgrade.checks.push(basis);
        }

        function cancel(): void {
            fakeUpgrade.cancels++;
        }
    }

    QtObject {
        id: fakeChanges

        property int count: 0
        property int revision: 0
        property var states: ({})
        property var renamed: []

        function option_state(name: string): string {
            return fakeChanges.states[name] || "";
        }

        function stage_rename(from: string, to: string): string {
            fakeChanges.renamed = [from, to];
            return "not <b>possible</b>";
        }
    }

    QtObject {
        id: fakeApp

        readonly property var upgradeModel: fakeUpgrade
        readonly property var changeModel: fakeChanges
        readonly property var homeModel: "home"
        readonly property bool vibrancy: false
        readonly property QtObject optionModel: QtObject {
            function open_in_editor(file: string, line: int): void {
                root.opened = [file, line];
            }
        }

        function showOption(name: string, model: var): void {
            root.opened = [name, model];
        }
    }

    Component {
        id: pageComponent

        UpgradePage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        property var page: null

        function init(): void {
            fakeUpgrade.checking = false;
            fakeUpgrade.next_release = "";
            fakeUpgrade.basis = "";
            fakeUpgrade.rows = [];
            fakeUpgrade.error = "";
            fakeUpgrade.checks = [];
            fakeChanges.states = {};
            page = createTemporaryObject(pageComponent, root);
            verify(page !== null);
        }

        function notice(kind: string, blocks: bool): var {
            return {
                option: "a.old",
                kind: kind,
                to: kind === "renamed" ? "a.new" : "",
                text: "",
                blocks: blocks,
                places: [
                    {
                        file: "/flake/configuration.nix",
                        line: 7,
                        display: "configuration.nix",
                        local: true
                    }
                ]
            };
        }

        function show(basis: string, rows: var): var {
            fakeUpgrade.basis = basis;
            fakeUpgrade.rows = rows;
            const list = findChild(page, "upgradeList");
            tryVerify(() => list.itemAtIndex(0) !== null);
            return list.itemAtIndex(0);
        }

        function test_theChosenInputsAreChecked(): void {
            fakeUpgrade.next_release = "26.05";
            const box = findChild(page, "upgradeBasis");
            compare(box.options.length, 3);
            box.picked("release");
            page.actions[1].trigger();
            compare(fakeUpgrade.checks, ["release"]);
            fakeUpgrade.checking = true;
            page.actions[1].trigger();
            compare(fakeUpgrade.cancels, 1);
        }

        function test_aRollingBranchHasNoNextRelease(): void {
            compare(findChild(page, "upgradeBasis").options.length, 2);
        }

        function test_aGeneratedOptionIsStagedUnderItsNewName(): void {
            fakeChanges.states = {
                "a.old": "managed"
            };
            const stage = findChild(show("current", [notice("renamed", false)]), "upgradeStage");
            verify(stage.visible);
            stage.clicked();
            compare(fakeChanges.renamed, ["a.old", "a.new"]);
            verify(findChild(page, "upgradeError").text.includes("&lt;b&gt;"));
        }

        function test_nothingIsStagedForInputsThatAreNotInUse(): void {
            fakeChanges.states = {
                "a.old": "managed"
            };
            const row = show("newest", [notice("renamed", false)]);
            verify(!findChild(row, "upgradeStage").visible);
            verify(!findChild(row, "upgradeShow").visible);
            verify(findChild(row, "upgradeCopy").visible);
        }

        function test_anOptionOfAnotherFileOpensInTheEditor(): void {
            const row = show("current", [notice("renamed", false)]);
            verify(!findChild(row, "upgradeStage").visible);
            findChild(row, "upgradePlace").clicked();
            compare(root.opened, ["/flake/configuration.nix", 7]);
        }

        function test_aHomeOptionOpensWithTheHomeModel(): void {
            page.openOption("home-manager.users.alice.a.new");
            compare(root.opened, ["home-manager.users.alice.a.new", "home"]);
        }

        function test_anUnknownOptionSaysThatMoreCanFollow(): void {
            show("current", [notice("unknown", true)]);
            verify(findChild(page, "upgradeStopped").visible);
            verify(!findChild(page, "upgradePlaceholder").visible);
        }

        function test_anEmptyResultAndAFailureReadDifferently(): void {
            const placeholder = findChild(page, "upgradePlaceholder");
            const before = placeholder.text;
            fakeUpgrade.basis = "current";
            verify(placeholder.text !== before);
            fakeUpgrade.basis = "";
            fakeUpgrade.error = "no <b>flake</b>";
            verify(placeholder.explanation.includes("&lt;b&gt;"));
        }

        name: "UpgradePage"
        when: windowShown
    }
}
