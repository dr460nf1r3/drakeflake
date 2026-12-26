import QtQuick
import QtTest

import "../src/qml/pages/recipes"

Item {
    id: root

    width: 800
    height: 1200

    FakeApp {
        id: fakeApp

        pageParent: root

        recipesModel: FakeModel {
            id: fakeModel

            property var current: null
            property string error: ""
            property bool looking: false
            // Each call with its arguments.
            property var calls: []

            function open(id: string): void {
                fakeModel.note(["open", id]);
            }

            function close(): void {
                fakeModel.note(["close"]);
            }

            function answer(question: string, value: string): void {
                fakeModel.note(["answer", question, value]);
            }

            function choose_user(user: string): void {
                fakeModel.note(["choose_user", user]);
            }

            function keep(option: string, kept: bool): void {
                fakeModel.note(["keep", option, kept]);
            }

            function turn_off(option: string, off: bool): void {
                fakeModel.note(["turn_off", option, off]);
            }

            function tick(step: string): void {
                fakeModel.note(["tick", step]);
            }

            function stage(): void {
                fakeModel.note(["stage"]);
            }

            function remove(): void {
                fakeModel.note(["remove"]);
            }

            function retry(): void {
                fakeModel.note(["retry"]);
            }

            function note(call: var): void {
                fakeModel.calls = fakeModel.calls.concat([call]);
            }

            of: "RecipesModel"
            helpers: ["calls", "note"]
        }
        changeModel: FakeModel {
            property int count: 0
            property bool ready: true

            of: "ChangeModel"
        }
    }

    Component {
        id: pageComponent

        RecipePage {
            app: fakeApp
            recipe: "battery"
            width: root.width
            height: root.height
        }
    }

    TestCase {
        id: testCase

        property var page: null

        function show(changes: var): void {
            fakeModel.current = fakeModel.like("current", Object.assign({
                id: "battery",
                title: "Make my laptop battery last longer",
                known: true,
                missing: null,
                effect: null,
                home: null,
                user: null,
                conflicts: [],
                rows: []
            }, changes));
        }

        function init(): void {
            testCase.show({});
            fakeModel.error = "";
            fakeApp.changeModel.count = 0;
            testCase.page = createTemporaryObject(pageComponent, root);
            tryCompare(fakeModel, "calls", [["open", "battery"]]);
            fakeModel.calls = [];
        }

        function cleanup(): void {
            testCase.page.destroy();
            testCase.page = null;
            wait(0);
            fakeModel.calls = [];
        }

        function part(name: string): var {
            return findChild(testCase.page, name);
        }

        function action(name: string): var {
            return testCase.page.actions.find(action => action.objectName === name);
        }

        function choice(value: string, missing: var): var {
            return {
                value: value,
                text: value,
                hint: "",
                missing: missing
            };
        }

        function test_anAnswerThatDoesNotWorkIsHiddenWithItsReason(): void {
            testCase.show({
                questions: [
                    {
                        id: "tool",
                        kind: "choice",
                        text: "What should save power?",
                        answer: "profiles",
                        choices: [testCase.choice("profiles", null), testCase.choice("tlp", {
                                kind: "option",
                                name: "services.tlp.enable"
                            })]
                    }
                ]
            });
            const question = part("question_tool");
            const picker = findChild(question, "answerPicker");
            compare(picker.options.map(option => option.value), ["profiles"]);
            const reasons = findChild(question, "questionReasons");
            verify(reasons.visible);
            verify(reasons.text.includes("services.tlp.enable"), reasons.text);

            picker.picked("profiles");
            compare(fakeModel.calls, [["answer", "tool", "profiles"]]);
        }

        function test_rareQuestionsAreUnderMore(): void {
            const asked = (id, rare) => ({
                        id: id,
                        kind: "switch",
                        text: id,
                        answer: "no",
                        rare: rare,
                        choices: [testCase.choice("no", null), testCase.choice("yes", null)]
                    });
            testCase.show({
                questions: [asked("often", false), asked("seldom", true)]
            });
            verify(part("question_often").visible);
            verify(!part("question_seldom").visible);

            part("recipeMore").clicked();
            verify(part("question_seldom").visible);

            const toggle = findChild(part("question_seldom"), "answerSwitch");
            toggle.toggle();
            toggle.toggled();
            compare(fakeModel.calls, [["answer", "seldom", "yes"]]);
        }

        function test_aRecipeThatDoesNotWorkShowsOnlyTheReason(): void {
            testCase.show({
                missing: {
                    kind: "option",
                    name: "programs.steam.enable"
                }
            });
            verify(part("recipeMissing").visible);
            verify(part("recipeMissing").text.includes("programs.steam.enable"));
            verify(!action("recipeStage").enabled);
        }

        function test_aRivalIsTurnedOffOnlyByTheButton(): void {
            const rival = off => testCase.show({
                    conflicts: [
                        {
                            option: "services.power-profiles-daemon.enable",
                            title: "Power management",
                            off: off
                        }
                    ],
                    stageable: off
                });
            rival(false);
            verify(!action("recipeStage").enabled);
            verify(part("recipeConflict").text.includes("services.power-profiles-daemon.enable"));
            part("recipeConflict").actions[0].trigger();
            compare(fakeModel.calls, [["turn_off", "services.power-profiles-daemon.enable", true]]);

            rival(true);
            tryVerify(() => part("recipeConflict").text.includes("will be turned off"));
            action("recipeStage").trigger();
            compare(fakeModel.calls[1], ["stage"]);
        }

        function test_aValueOfTheUserCanStay(): void {
            testCase.show({
                rows: [
                    {
                        kind: "option",
                        name: "services.tlp.enable",
                        now: "<b>false</b>",
                        then: "true",
                        state: "set",
                        files: ["power.nix"],
                        keepable: true
                    }
                ]
            });
            const row = part("result_services.tlp.enable");
            const values = findChild(row, "resultValues");
            compare(values.text, "Now: <b>false</b>. Then: true.");
            compare(values.textFormat, Text.PlainText);
            compare(findChild(row, "resultFiles").text, "Set in power.nix");

            const keep = findChild(row, "resultKeep");
            keep.toggle();
            keep.toggled();
            compare(fakeModel.calls, [["keep", "services.tlp.enable", true]]);
        }

        function test_theChecklistIsTickedAndCopied(): void {
            testCase.show({
                effect: "reboot",
                steps: [
                    {
                        id: "check",
                        text: "Check it.",
                        command: "sudo tlp-stat -b"
                    }
                ]
            });
            verify(part("recipeEffect").visible);
            const step = part("step_check");
            compare(findChild(step, "stepCommand").text, "sudo tlp-stat -b");
            const tick = findChild(step, "stepTick");
            tick.toggle();
            tick.toggled();
            compare(fakeModel.calls, [["tick", "check"]]);
        }

        function test_whatFitsAlreadyNeedsNothing(): void {
            testCase.show({
                done: true
            });
            verify(part("recipeDone").visible);
            compare(part("recipeDone").text, "Nothing to do. Everything is set already.");
            fakeApp.changeModel.count = 1;
            compare(part("recipeDone").text, "Nothing left to stage. Review and apply the changes next.");
        }

        function test_onlyAUsedRecipeCanBeRemoved(): void {
            verify(!action("recipeRemove").visible);
            testCase.show({
                used: true
            });
            verify(action("recipeRemove").visible);
            action("recipeRemove").trigger();
            compare(fakeModel.calls, [["remove"]]);
        }

        function test_theUserIsOnlyAskedForWithSeveral(): void {
            const groups = [
                {
                    name: "docker",
                    root: true
                }
            ];
            testCase.show({
                groups: groups,
                users: ["alice"],
                user: "alice"
            });
            verify(!part("recipeUser").visible);
            verify(part("recipeGroups").text.includes("docker"));

            testCase.show({
                groups: groups,
                users: ["alice", "bob"]
            });
            verify(part("recipeUser").visible);
            part("recipeUser").picked("bob");
            compare(fakeModel.calls, [["choose_user", "bob"]]);
        }

        function test_anErrorCanBeTriedAgain(): void {
            fakeModel.error = "evaluation failed";
            verify(part("recipeError").visible);
            part("recipeError").actions[0].trigger();
            compare(fakeModel.calls, [["retry"]]);
        }

        name: "RecipePage"
        when: windowShown
    }
}
