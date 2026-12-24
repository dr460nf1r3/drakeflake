import QtQuick
import QtTest

import "../src/qml/pages/inputs"
import "../src/qml/pages/inputs/steps.js" as Steps

Item {
    id: root

    function stateOf(state: string, step: string): var {
        return {
            state: state,
            step: step,
            changes: [],
            cut: false,
            note: "",
            committed: false,
            can_put_back: false
        };
    }

    width: 800
    height: 700

    QtObject {
        id: fakeInputs

        property bool previewing: false
        property var preview: null
        property var guided: root.stateOf("idle", "")
        property var calls: []

        function guided_start(): string {
            fakeInputs.calls.push("start");
            return "";
        }

        function guided_apply(mode: string): string {
            fakeInputs.calls.push("apply " + mode);
            return "busy";
        }

        function guided_put_back(): string {
            fakeInputs.calls.push("back");
            return "";
        }

        function guided_start_over(): void {
            fakeInputs.calls.push("again");
        }
    }

    QtObject {
        id: fakeApp

        readonly property var inputsModel: fakeInputs
        readonly property QtObject systemModel: QtObject {
            property bool running: false
            property var capabilities: ({
                    rebuild: ["build", "guard", "switch"]
                })

            function cancel(): void {
                fakeInputs.calls.push("cancel");
            }
        }
    }

    Component {
        id: pageComponent

        GuidedUpdatePage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        id: testCase

        property var page: null

        function action(name: string): var {
            return testCase.page.actions.find(action => action.objectName === name);
        }

        function preview(fetched: int): var {
            return {
                error: "",
                moved: [
                    {
                        input: "nixpkgs",
                        from: "1111111",
                        to: "2222222"
                    }
                ],
                changes: null,
                built: [],
                generated: 0,
                fetched: fetched,
                download: "1 MiB",
                unpacked: "2 MiB"
            };
        }

        function init(): void {
            fakeInputs.calls = [];
            fakeInputs.preview = null;
            fakeInputs.guided = root.stateOf("idle", "");
            fakeApp.systemModel.running = false;
            testCase.page = createTemporaryObject(pageComponent, root);
        }

        function test_the_update_starts_after_the_preview(): void {
            verify(!action("guidedStart").visible);

            fakeInputs.preview = preview(3);
            verify(action("guidedStart").visible);
            verify(action("guidedStart").enabled);
            action("guidedStart").trigger();
            compare(fakeInputs.calls, ["start"]);

            fakeInputs.preview = preview(0);
            verify(!action("guidedStart").enabled);
        }

        function test_nothing_is_applied_before_the_comparison(): void {
            fakeInputs.guided = root.stateOf("running", "build");
            verify(!action("guidedApply").visible);
            verify(action("guidedCancel").visible);

            const ready = root.stateOf("ready", "apply");
            ready.changes = ["git: 1 → 2"];
            fakeInputs.guided = ready;
            compare(findChild(testCase.page, "guidedChanges").text, "git: 1 → 2");
            action("guidedApply").trigger();
            compare(fakeInputs.calls, ["apply guard"]);
            verify(findChild(testCase.page, "guidedStopped").text.includes("busy"));
        }

        function test_a_failed_build_offers_the_way_back(): void {
            const failed = root.stateOf("failed", "build");
            failed.can_put_back = true;
            fakeInputs.guided = failed;
            verify(!action("guidedApply").visible);
            verify(findChild(testCase.page, "guidedStopped").text.includes("running system is the old one"));
            action("guidedPutBack").trigger();
            compare(fakeInputs.calls, ["back"]);
        }

        function test_a_system_that_was_not_kept_can_be_applied_again(): void {
            fakeInputs.guided = root.stateOf("failed", "apply");
            verify(action("guidedApply").visible);
            verify(action("guidedAgain").visible);
        }

        function test_steps_data(): var {
            const failed = {
                error: "no",
                moved: []
            };

            return [
                {
                    tag: "previewing",
                    previewing: true,
                    preview: null,
                    guided: root.stateOf("idle", ""),
                    states: "running,waiting,waiting,waiting,waiting,waiting"
                },
                {
                    tag: "failed preview",
                    previewing: false,
                    preview: failed,
                    guided: root.stateOf("idle", ""),
                    states: "failed,waiting,waiting,waiting,waiting,waiting"
                },
                {
                    tag: "ready",
                    previewing: false,
                    preview: null,
                    guided: root.stateOf("ready", "apply"),
                    states: "done,done,done,done,waiting,waiting"
                },
                {
                    tag: "failed build",
                    previewing: false,
                    preview: null,
                    guided: root.stateOf("failed", "build"),
                    states: "done,done,failed,waiting,waiting,waiting"
                },
                {
                    tag: "not committed",
                    previewing: false,
                    preview: null,
                    guided: root.stateOf("applied", ""),
                    states: "done,done,done,done,done,skipped"
                }
            ];
        }

        function test_steps(data: var): void {
            compare(Steps.order.map(name => Steps.stateOf(name, data.previewing, data.preview, data.guided)).join(), data.states);
        }

        name: "GuidedUpdatePage"
        when: windowShown
    }
}
