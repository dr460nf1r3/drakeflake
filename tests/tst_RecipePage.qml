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
                refusals: [],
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

        function test_aDisabledStageSaysWhy_data(): var {
            const unfree = {
                attr: "steam",
                byHand: null
            };
            return [
                {
                    tag: "unfree",
                    state: {
                        problems: [unfree]
                    },
                    reason: "Allow steam first."
                },
                {
                    tag: "conflict",
                    state: {
                        conflicts: [
                            {
                                option: "services.tlp.enable",
                                title: "",
                                off: false
                            }
                        ]
                    },
                    reason: "Turn off what does not work together with this recipe first."
                },
                {
                    tag: "user",
                    state: {
                        needs_user: true
                    },
                    reason: "Choose a user first."
                },
                {
                    tag: "answer",
                    state: {
                        questions: [
                            {
                                id: "folder",
                                kind: "text",
                                text: "Which folder?",
                                help: "",
                                example: "/srv",
                                optional: false,
                                rare: false,
                                answer: "",
                                detected: false,
                                problem: "empty",
                                choices: []
                            }
                        ]
                    },
                    reason: "Answer all questions first."
                },
                {
                    tag: "input",
                    state: {
                        inputs: [
                            {
                                id: "made",
                                flake: "github:made/up",
                                module: "default"
                            }
                        ]
                    },
                    reason: "Add the missing input first."
                },
                {
                    tag: "refusal",
                    state: {
                        refusals: ["Nobody could log in."]
                    },
                    reason: "Change the answers first. The message below says why."
                },
                {
                    tag: "step",
                    state: {
                        steps: [
                            {
                                id: "read",
                                text: "Read it.",
                                command: "true",
                                line: "",
                                before: true,
                                must: true,
                                ticked: false
                            }
                        ]
                    },
                    reason: "Tick the required step below first."
                },
                {
                    tag: "reading",
                    state: {
                        known: false
                    },
                    reason: "The present values are still being read."
                },
                {
                    tag: "ready",
                    state: {
                        stageable: true
                    },
                    reason: ""
                }
            ];
        }

        function test_aDisabledStageSaysWhy(data: var): void {
            testCase.show(Object.assign({
                stageable: false,
                done: false,
                groups: [],
                problems: [],
                questions: [],
                inputs: [],
                steps: [],
                needs_user: false
            }, data.state));
            const line = part("recipeBlocker");
            compare(line.visible, data.reason.length > 0);
            if (data.reason.length > 0) {
                compare(line.text, "Not ready to stage. " + data.reason);
                compare(testCase.page.actions.find(action => action.objectName === "recipeStage").tooltip, data.reason);
            }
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
            compare(values.text, "<b>false</b>  →  true");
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
                needs_user: true,
                groups: groups,
                users: ["alice"],
                user: "alice"
            });
            verify(!part("recipeUser").visible);
            verify(part("recipeGroups").text.includes("docker"));

            testCase.show({
                needs_user: true,
                groups: groups,
                users: ["alice", "bob"]
            });
            verify(part("recipeUser").visible);
            part("recipeUser").picked("bob");
            compare(fakeModel.calls, [["choose_user", "bob"]]);

            testCase.show({
                needs_user: true,
                users: []
            });
            verify(part("recipeNobody").visible);
        }

        function test_aTypedAnswerIsSentAsItIs(): void {
            const asked = problem => ({
                        id: "key",
                        kind: "text",
                        text: "What is the public key?",
                        answer: "ssh",
                        example: "ssh-ed25519 AAAA",
                        problem: problem
                    });
            testCase.show({
                questions: [asked("not-a-public-key")]
            });
            const question = part("question_key");
            const field = findChild(question, "answerField");
            verify(field.visible);
            verify(!findChild(question, "answerPicker").visible);
            compare(field.text, "ssh");
            verify(findChild(question, "questionProblem").text.includes("public SSH key"));

            field.forceActiveFocus();
            field.cursorPosition = field.length;
            keyClick(Qt.Key_Space);
            compare(fakeModel.calls, [["answer", "key", "ssh "]]);

            // The model answers without the space, which the user may still need.
            testCase.show({
                questions: [asked(null)]
            });
            compare(field.text, "ssh ");
            verify(!findChild(question, "questionProblem").visible);
        }

        function test_aListHasALineForEachItem(): void {
            testCase.show({
                questions: [
                    {
                        id: "folders",
                        kind: "list",
                        text: "Which folders?",
                        answer: "/home"
                    }
                ]
            });
            const field = findChild(part("question_folders"), "answerLines");
            verify(field.visible);
            compare(field.text, "/home");
            field.forceActiveFocus();
            field.cursorPosition = field.length;
            keyClick(Qt.Key_Return);
            keyClick(Qt.Key_Slash);
            compare(fakeModel.calls.pop(), ["answer", "folders", "/home\n/"]);
        }

        function test_aSecretIsAPathOrOneOfSops(): void {
            testCase.show({
                questions: [
                    {
                        id: "password",
                        kind: "secret",
                        text: "Where is the password?",
                        answer: "",
                        problem: "empty",
                        choices: [testCase.choice("sops:restic", null)]
                    }
                ]
            });
            const question = part("question_password");
            verify(findChild(question, "questionSecret").visible);
            const picker = findChild(question, "answerPicker");
            verify(picker.options[0].label.includes("restic"));
            picker.picked("sops:restic");
            compare(fakeModel.calls, [["answer", "password", "sops:restic"]]);
        }

        function test_aRefusalIsShown(): void {
            testCase.show({
                refusals: ["Nobody <b>could</b> log in."]
            });
            verify(part("recipeRefusal").visible);
            verify(!part("recipeRefusal").text.includes("<b>"));
            verify(!action("recipeStage").enabled);
        }

        function test_aMissingFlakeOpensTheInputs(): void {
            const opened = [];
            fakeApp.sectionPages = {
                inputs: {
                    add: flake => opened.push(flake)
                }
            };
            testCase.show({
                inputs: [
                    {
                        id: "musnix",
                        flake: "github:musnix/musnix",
                        module: "musnix"
                    }
                ]
            });
            verify(part("recipeInput").text.includes("github:musnix/musnix"));
            part("recipeInput").actions[0].trigger();
            compare(opened, ["github:musnix/musnix"]);
        }

        function test_aNeededStepSaysSo(): void {
            const step = ticked => testCase.show({
                    steps: [
                        {
                            id: "license",
                            text: "Read the licence.",
                            line: "nixpkgs.config.nvidia.acceptLicense = true;",
                            before: true,
                            must: true,
                            ticked: ticked
                        }
                    ]
                });
            step(false);
            verify(findChild(part("step_license"), "stepMust").visible);
            compare(findChild(part("step_license"), "stepLine").text, "nixpkgs.config.nvidia.acceptLicense = true;");
            step(true);
            verify(!findChild(part("step_license"), "stepMust").visible);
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
