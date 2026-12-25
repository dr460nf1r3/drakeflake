import QtQuick
import QtTest

import "../src/qml/pages/optiondetails"
import "../src/qml/pages/ownfiles"
import "../src/qml/pages/ownfiles/open.js" as OwnFiles

Item {
    id: root

    width: 800
    height: 600

    FakeOwnFiles {
        id: fakeOwn
    }

    QtObject {
        id: fakeStack

        property var pages: []

        function push(page: var): void {
            fakeStack.pages = fakeStack.pages.concat([page]);
        }

        function removePage(page: var): void {
            fakeStack.pages = fakeStack.pages.filter(each => each !== page);
        }
    }

    QtObject {
        id: fakeApp

        readonly property var checkupModel: fakeOwn
        readonly property var pageStack: fakeStack
        readonly property string highlightTheme: ""
        readonly property QtObject systemModel: QtObject {
            property bool running: false
        }
        readonly property QtObject changeModel: QtObject {
            property int revision: 0
            property string state: "managed"

            function validate(type: string, input: string): string {
                return input === "bad" ? "not <b>good</b>" : "";
            }

            function option_state(name: string): string {
                return fakeApp.changeModel.state;
            }
        }

        function createPage(component: Component, properties: var): var {
            return component.createObject(root, Object.assign({
                width: root.width,
                height: root.height
            }, properties));
        }
    }

    Component {
        id: managedComponent

        ManagedActions {
            app: fakeApp
            setting: ({
                    kind: "option",
                    name: "a.b",
                    specialisation: ""
                })
        }
    }

    Component {
        id: valueComponent

        CurrentValueSection {
            app: fakeApp
            width: root.width
            info: ({
                    name: "a.b",
                    type: "string",
                    valueState: "ready",
                    valueDisplay: "x",
                    locations: [
                        {
                            file: "/flake/a.nix",
                            display: "a.nix",
                            line: 3,
                            local: true
                        },
                        {
                            file: "/nix/store/b.nix",
                            display: "/nix/store/b.nix",
                            line: 1,
                            local: false
                        }
                    ]
                })
        }
    }

    TestCase {
        id: testCase

        function init(): void {
            fakeOwn.reset();
            fakeStack.pages = [];
            fakeApp.changeModel.state = "managed";
        }

        function cleanup(): void {
            for (const page of fakeStack.pages)
                page.destroy();
        }

        function action(page: var, name: string): var {
            return Array.from(page.actions).find(action => action.objectName === name);
        }

        function test_theReviewStaysOpenUntilTheValueIsChecked(): void {
            OwnFiles.review(fakeApp);
            const page = fakeStack.pages[0];
            verify(!action(page, "writeOwn").visible);

            fakeOwn.own_files = fakeOwn.state({
                plan: [
                    {
                        file: "a.nix",
                        diff: "@@ -1 +1 @@\n-a\n+b",
                        more: 0,
                        hosts: "alpha, beta",
                        incomplete: true
                    },
                    {
                        file: "drakeflake.nix",
                        diff: "@@ -1 +1 @@\n-a\n+b",
                        more: 0,
                        hosts: "",
                        incomplete: false
                    }
                ],
                notes: ["<b>c.d</b> stays"],
                moves: true
            });
            compare(action(page, "writeOwn").text, "Change 2 Files");
            verify(findChild(page, "changedHosts").text.startsWith("Used by: alpha, beta."));
            verify(findChild(page, "ownNote").text.includes("&lt;b&gt;"));
            verify(findChild(page, "ownCommitNote").text.includes("all of these files"));

            action(page, "writeOwn").trigger();
            compare(fakeOwn.calls, [["apply_own"]]);

            fakeOwn.settle("checking");
            action(page, "closeOwn").trigger();
            compare(fakeOwn.calls.pop(), ["drop_own"]);
            compare(fakeStack.pages.length, 0);

            fakeOwn.settle("done");
            action(page, "closeOwn").trigger();
            compare(fakeOwn.calls.pop(), ["dismiss_own"]);
            page.destroy();
        }

        function test_thePageShrinksWithItsPlan(): void {
            OwnFiles.review(fakeApp);
            const page = fakeStack.pages[0];
            fakeOwn.own_files = fakeOwn.state({
                plan: Array.from({
                    length: 12
                }, (none, index) => ({
                            file: index + ".nix",
                            diff: "@@ -1 +1 @@\n-a\n+b",
                            more: 0,
                            hosts: "",
                            incomplete: false
                        }))
            });
            tryVerify(() => page.flickable.contentHeight > root.height);
            page.flickable.contentY = 100;
            fakeOwn.settle("done");
            tryVerify(() => page.flickable.contentHeight < root.height / 2);
            tryCompare(page.flickable, "contentY", 0);
        }

        function test_aRefusalIsShownAsText(): void {
            OwnFiles.review(fakeApp);
            const placeholder = findChild(fakeStack.pages[0], "ownPlaceholder");
            fakeOwn.own_files = fakeOwn.state({
                planning: true
            });
            verify(placeholder.busy);
            fakeOwn.own_files = fakeOwn.state({
                error: "no <b>file</b>"
            });
            verify(placeholder.explanation.includes("&lt;b&gt;"));
        }

        function test_undoIsOfferedWhenTheValueIsNotAsExpected_data(): var {
            return ["done", "undone", "failed", "checking"].map(state => ({
                        tag: state,
                        undo: false
                    })).concat(["different", "broken", "unknown"].map(state => ({
                        tag: state,
                        undo: true
                    })));
        }

        function test_undoIsOfferedWhenTheValueIsNotAsExpected(data: var): void {
            OwnFiles.review(fakeApp);
            const message = findChild(fakeStack.pages[0], "ownOutcome");
            verify(!message.visible);
            fakeOwn.settle(data.tag);
            verify(message.visible);
            verify(!message.text.includes("<b>") && !message.text.includes("<i>"));
            compare(action(message, "undoOwn").visible, data.undo);
        }

        function test_aChangeIsPlannedForTheFile(): void {
            OwnFiles.change(fakeApp, {
                name: "a.b",
                type: "string",
                kind: "string"
            }, {
                file: "/flake/a.nix",
                display: "a.nix",
                line: 3
            }, "old");
            const page = fakeStack.pages[0];
            const show = action(page, "showOwnChange");
            compare(findChild(page, "changePlace").text, "a.nix, line 3");
            verify(!show.enabled);
            page.editText = "bad";
            verify(!show.enabled);
            page.editText = "new";
            show.trigger();
            compare(fakeOwn.calls, [["plan_change", "a.b", "string", "/flake/a.nix", "new"]]);
            compare(fakeStack.pages.length, 2);

            fakeOwn.settle("writing");
            compare(fakeStack.pages.length, 1);
            verify(fakeStack.pages[0] !== page);
        }

        function test_aFileThatCannotTakeTheSettingSaysWhy(): void {
            OwnFiles.move(fakeApp, "a.b");
            compare(fakeOwn.calls, [["list_targets", "a.b"]]);
            const page = fakeStack.pages[0];
            fakeOwn.own_files = fakeOwn.state({
                targets: [
                    {
                        file: "a.nix",
                        refusal: "It is <b>full</b>."
                    }
                ]
            });
            tryVerify(() => findChild(page, "moveTarget") !== null);
            verify(!findChild(page, "moveTarget").enabled);
            compare(findChild(page, "moveRefusal").text, "It is <b>full</b>.");
            compare(findChild(page, "moveRefusal").textFormat, Text.PlainText);

            fakeOwn.own_files = fakeOwn.state({
                targets: [
                    {
                        file: "b.nix",
                        refusal: ""
                    }
                ]
            });
            tryVerify(() => findChild(page, "moveTarget").text === "b.nix");
            findChild(page, "moveTarget").clicked();
            compare(fakeOwn.calls.pop(), ["plan_move", "a.b", "b.nix"]);
            compare(fakeStack.pages.length, 2);
        }

        function test_onlyASavedSettingOfTheConfigurationMoves(): void {
            const actions = createTemporaryObject(managedComponent, root);
            const move = findChild(actions, "moveSetting");
            verify(move.visible && move.enabled);
            move.clicked();
            compare(fakeOwn.calls, [["list_targets", "a.b"]]);

            fakeApp.changeModel.state = "reset";
            fakeApp.changeModel.revision++;
            verify(!move.enabled);

            actions.setting = {
                kind: "option",
                name: "a.b",
                specialisation: "gaming"
            };
            verify(!move.visible);
            actions.setting = {
                kind: "package",
                name: "git",
                specialisation: ""
            };
            verify(!move.visible);
        }

        function test_thePagesOutliveTheRowThatOpenedThem(): void {
            const actions = managedComponent.createObject(root);
            findChild(actions, "moveSetting").clicked();
            const move = fakeStack.pages[0];
            actions.destroy();
            wait(0);

            fakeOwn.own_files = fakeOwn.state({
                targets: [
                    {
                        file: "b.nix",
                        refusal: ""
                    }
                ]
            });
            tryVerify(() => findChild(move, "moveTarget") !== null);
            findChild(move, "moveTarget").clicked();
            compare(fakeStack.pages.length, 2);

            const review = fakeStack.pages[1];
            move.destroy();
            fakeStack.removePage(move);
            wait(0);
            fakeOwn.settle("done");
            action(review, "closeOwn").trigger();
            compare(fakeStack.pages.length, 0);
            review.destroy();
        }

        function test_theFilesOfTheOptionAreLookedAtAgainAfterAWrite(): void {
            const section = createTemporaryObject(valueComponent, root);
            const look = ["look_at", "a.b", "string", ["/flake/a.nix"]];
            compare(fakeOwn.calls[0], look);
            wait(0);

            fakeOwn.own_files = fakeOwn.state({
                option: "other",
                places: {
                    "/flake/a.nix": {
                        input: "x",
                        refusal: "",
                        generated: false
                    }
                }
            });
            verify(!findChild(section, "changeInFile").visible);
            fakeOwn.own_files = fakeOwn.state(Object.assign({}, fakeOwn.own_files, {
                option: "a.b"
            }));
            verify(findChild(section, "changeInFile").visible);

            fakeOwn.calls = [];
            fakeOwn.settle("done");
            tryVerify(() => fakeOwn.calls.length === 1);
            compare(fakeOwn.calls[0], look);
        }

        name: "OwnFiles"
        when: windowShown
    }
}
