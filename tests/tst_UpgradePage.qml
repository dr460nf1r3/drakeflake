import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    property var opened: []

    width: 800
    height: 600

    FakeModel {
        id: fakeUpgrade

        property int loads: 0
        property bool checking: false
        property string next_release: ""
        property string basis: ""
        property var rows: []
        property string error: ""
        property var new_options: []
        property string new_options_state: ""
        property string new_options_error: ""
        property var checks: []
        property int cancels: 0

        function load(): void {
            fakeUpgrade.loads++;
        }

        function check(basis: string): void {
            fakeUpgrade.checks.push(basis);
        }

        function cancel(): void {
            fakeUpgrade.cancels++;
        }

        of: "UpgradeModel"
        helpers: ["loads", "checks", "cancels"]
    }

    FakeOwnFiles {
        id: fakeOwn
    }

    FakeModel {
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

        of: "ChangeModel"
        helpers: ["states", "renamed"]
    }

    FakeApp {
        id: fakeApp

        function createPage(component: Component, properties: var): var {
            return null;
        }

        upgradeModel: fakeUpgrade
        ownFilesModel: fakeOwn
        changeModel: fakeChanges

        homeModel: FakeModel {
            of: "OptionModel"
        }
        pageStack: QtObject {
            property int pushed: 0

            function push(page: var): void {
                fakeApp.pageStack.pushed++;
            }
        }
        systemModel: FakeModel {
            property bool target_ready: true
            property string target_error: ""
            property var home_users: like("home_users", ["alice", "bob"])
            property string selected: ""

            function select_home_user(user: string): void {
                fakeApp.systemModel.selected = user;
            }

            of: "SystemModel"
            helpers: ["selected"]
        }
        optionModel: FakeModel {
            function open_in_editor(file: string, line: int): void {
                root.opened = [file, line];
            }

            of: "OptionModel"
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
            fakeApp.shown = [];
            fakeUpgrade.checking = false;
            fakeUpgrade.next_release = "";
            fakeUpgrade.basis = "";
            fakeUpgrade.rows = [];
            fakeUpgrade.error = "";
            fakeUpgrade.new_options = [];
            fakeUpgrade.new_options_state = "";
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

        function test_anotherTargetLoadsAgain(): void {
            wait(0);
            const system = fakeApp.systemModel;
            const loads = fakeUpgrade.loads;
            system.target_ready = false;
            wait(0);
            compare(fakeUpgrade.loads, loads);
            system.target_ready = true;
            tryCompare(fakeUpgrade, "loads", loads + 1);

            system.target_ready = false;
            page.visible = false;
            system.target_ready = true;
            wait(0);
            compare(fakeUpgrade.loads, loads + 1);
            page.visible = true;
            compare(fakeUpgrade.loads, loads + 2);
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

        function test_aReleaseTheNewTargetLacksIsNotChecked(): void {
            fakeUpgrade.next_release = "26.05";
            const box = findChild(page, "upgradeBasis");
            box.picked("release");
            fakeUpgrade.next_release = "";
            compare(box.currentValue, "current");
            page.actions[1].trigger();
            compare(fakeUpgrade.checks, ["current"]);
        }

        function test_anotherChoiceEmptiesThePageUntilTheNextCheck(): void {
            show("current", [notice("renamed", false)]);
            fakeUpgrade.new_options = [added("used", 0)];
            const placeholder = findChild(page, "upgradePlaceholder");
            verify(!placeholder.visible);

            const box = findChild(page, "upgradeBasis");
            box.picked("newest");
            verify(placeholder.visible);
            verify(placeholder.helpfulAction !== null);
            compare(findChild(page, "upgradeList").count, 0);

            box.picked("current");
            verify(!placeholder.visible);
        }

        function test_aCheckStartedElsewhereIsTheChosenOne(): void {
            show("newest", [notice("renamed", false)]);
            compare(findChild(page, "upgradeBasis").currentValue, "newest");

            const later = createTemporaryObject(pageComponent, root);
            compare(findChild(later, "upgradeBasis").currentValue, "newest");
            compare(findChild(later, "upgradeList").count, 1);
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

        function test_ownFilesAreRenamedForTheInputsInUse(): void {
            const wanted = {
                from: "a.old",
                to: "a.new",
                file: "/flake/configuration.nix"
            };
            fakeOwn.reset();
            const row = show("current", [notice("renamed", false), notice("renamed", true), notice("removed", false)]);
            const rename = findChild(row, "upgradeRename");
            verify(rename.visible);
            rename.clicked();
            page.actions[2].trigger();
            compare(fakeOwn.calls, [["plan_renames", [wanted]], ["plan_renames", [wanted, wanted]]]);
            compare(fakeApp.pageStack.pushed, 2);

            fakeUpgrade.basis = "newest";
            verify(!page.actions[2].visible);
            verify(!findChild(show("newest", [notice("renamed", false)]), "upgradeRename").visible);
        }

        function test_aSettingOfTheGeneratedFileAloneIsStagedOnly(): void {
            fakeChanges.states = {
                "a.old": "managed"
            };
            const row = show("current", [notice("renamed", false)]);
            verify(findChild(row, "upgradeStage").visible);
            verify(!findChild(row, "upgradeRename").visible);
            verify(!page.actions[2].visible);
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
            compare(fakeApp.shown, [["option", "home-manager.users.alice.a.new", "homeModel"]]);
            compare(fakeApp.systemModel.selected, "alice");
            page.openOption("home-manager.users.bob.a.new");
            compare(fakeApp.systemModel.selected, "bob");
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

        function added(reason: string, more: int): var {
            return {
                option: "programs.tool.enable",
                summary: "Whether to enable <b>tool</b>",
                type: "boolean",
                reason: reason,
                by: "programs.tool-cli",
                more: more
            };
        }

        function showAdded(basis: string): var {
            fakeUpgrade.new_options = [added("used", 0), added("related", 3)];
            fakeUpgrade.new_options_state = "found";
            fakeUpgrade.basis = basis;
            tryVerify(() => findChild(page, "newOptionRow") !== null);
            return findChild(page, "newOptionRow");
        }

        function test_newOptionsAreListedWhenNothingHasToChange(): void {
            const row = showAdded("current");
            verify(!findChild(page, "upgradePlaceholder").visible);
            verify(findChild(page, "upgradeSummary").visible);
            tryVerify(() => row.height > 0);
            compare(row.width, findChild(page, "upgradeList").width);
            findChild(row, "newOptionShow").clicked();
            compare(fakeApp.shown, [["option", "programs.tool.enable", ""]]);
        }

        function test_anOptionOfOtherInputsCanOnlyBeCopied(): void {
            const row = showAdded("newest");
            verify(!findChild(row, "newOptionShow").visible);
            verify(findChild(row, "newOptionCopy").visible);
        }

        function test_aNewModuleNamesTheNumberOfItsOtherOptions(): void {
            const first = showAdded("newest");
            const reason = findChild(first, "newOptionReason").text;
            verify(reason.includes("programs.tool-cli"));
            fakeUpgrade.new_options = [added("related", 3)];
            tryVerify(() => {
                const row = findChild(page, "newOptionRow");
                return row !== null && findChild(row, "newOptionReason").text.includes("3");
            });
        }

        function test_theReasonForNoNewOptionsIsShownNextToTheChanges(): void {
            fakeUpgrade.new_options_state = "nothing-older";
            show("current", [notice("removed", true)]);
            tryVerify(() => findChild(page, "newOptionsNote") !== null);
            verify(findChild(page, "newOptionsNote").visible);
        }

        function test_theReasonForNoNewOptionsIsShownWithoutChanges(): void {
            fakeUpgrade.new_options_state = "failed";
            fakeUpgrade.new_options_error = "no <b>network</b>";
            fakeUpgrade.basis = "newest";
            const placeholder = findChild(page, "upgradePlaceholder");
            verify(placeholder.visible);
            verify(placeholder.explanation.includes("&lt;b&gt;"));
        }

        name: "UpgradePage"
        when: windowShown
    }
}
