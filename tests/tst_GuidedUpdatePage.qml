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
            impact: null,
            note: "",
            commit: "",
            reboot: false,
            stop: "",
            undo_failed: false,
            can_put_back: false
        };
    }

    width: 800
    height: 700

    FakeModel {
        id: fakeInputs

        property bool previewing: false
        property var preview: null
        property var guided: root.stateOf("idle", "")
        property var calls: []
        readonly property FakeCaches caches: FakeCaches {
        }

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

        function guided_dismiss(): void {
            fakeInputs.calls.push("dismiss");
        }

        of: "InputsModel"
        helpers: ["calls"]
    }

    FakeApp {
        id: fakeApp

        inputsModel: fakeInputs

        consoleModel: FakeModel {
            id: fakeConsole

            property string last_line: ""

            of: "ConsoleModel"
        }
        systemModel: FakeModel {
            property bool running: false
            property bool target_ready: true
            property var capabilities: like("capabilities", {
                whole_system: true,
                rebuild: ["build", "guard", "switch"]
            })

            function cancel(): void {
                fakeInputs.calls.push("cancel");
            }

            of: "SystemModel"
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

            const nothing = preview(0);
            nothing.moved = [];
            fakeInputs.preview = nothing;
            verify(!action("guidedStart").enabled);
        }

        function test_an_undone_update_can_run_again(): void {
            fakeInputs.preview = preview(0);
            verify(action("guidedStart").enabled);
        }

        function test_a_built_system_that_was_not_applied_can_be_reached_again(): void {
            const nothing = preview(0);
            nothing.moved = [];
            const idle = root.stateOf("idle", "");
            idle.can_put_back = true;
            fakeInputs.guided = idle;
            fakeInputs.preview = nothing;
            verify(action("guidedStart").enabled);
            verify(findChild(testCase.page, "previewSummary").text.includes("already built"));
        }

        function test_a_cancelled_switch_does_not_promise_the_old_system(): void {
            const stopped = findChild(testCase.page, "guidedStopped");
            fakeInputs.guided = root.stateOf("cancelled", "build");
            verify(stopped.text.includes("running system is the old one"));

            fakeInputs.guided = root.stateOf("cancelled", "apply");
            verify(stopped.text.includes("can still run"), stopped.text);
        }

        function test_a_missing_password_and_a_way_back_are_no_failures(): void {
            const stopped = findChild(testCase.page, "guidedStopped");
            const at = stop => Object.assign(root.stateOf("cancelled", "apply"), {
                    stop: stop
                });

            fakeInputs.guided = at("no-rights");
            verify(stopped.text.includes("password"), stopped.text);
            verify(action("guidedApply").visible);

            fakeInputs.guided = at("went-back");
            verify(stopped.text.includes("was not kept"), stopped.text);
        }

        function test_the_end_asks_for_a_restart_for_a_new_kernel(): void {
            const done = findChild(testCase.page, "guidedDone");
            fakeInputs.guided = root.stateOf("applied", "");
            verify(!done.text.includes("Restart"), done.text);

            fakeInputs.guided = Object.assign(root.stateOf("applied", ""), {
                reboot: true
            });
            verify(done.text.includes("Restart"), done.text);
            verify(Steps.summary(fakeInputs.guided).includes("Restart"));
        }

        function test_the_build_shows_the_newest_line(): void {
            const progress = findChild(testCase.page, "guidedProgress");
            verify(!progress.visible);
            fakeInputs.guided = root.stateOf("running", "build");
            fakeConsole.last_line = "building firefox";
            verify(progress.visible);
            compare(progress.text, "building firefox");
        }

        function test_a_failed_undo_says_so(): void {
            const ready = root.stateOf("ready", "apply");
            ready.can_put_back = true;
            fakeInputs.guided = ready;
            const stopped = findChild(testCase.page, "guidedStopped");
            verify(!stopped.visible);

            const failed = Object.assign({}, ready);
            failed.undo_failed = true;
            fakeInputs.guided = failed;
            verify(stopped.visible);
            verify(stopped.text.includes("not put back"), stopped.text);
        }

        function test_the_reason_for_no_commit_data(): var {
            return [
                {
                    tag: "committed",
                    text: "is committed"
                },
                {
                    tag: "unchanged",
                    text: "no changes to commit"
                },
                {
                    tag: "off",
                    text: "automatic commits are off"
                },
                {
                    tag: "no-repository",
                    text: "not in a git repository"
                },
                {
                    tag: "failed",
                    text: "could not be committed"
                }
            ];
        }

        function test_the_reason_for_no_commit(data: var): void {
            const applied = root.stateOf("applied", "");
            applied.commit = data.tag;
            fakeInputs.guided = applied;
            verify(findChild(testCase.page, "guidedDone").text.includes(data.text));
        }

        function test_nothing_is_applied_before_the_comparison(): void {
            fakeInputs.guided = root.stateOf("running", "build");
            verify(!action("guidedApply").visible);
            verify(action("guidedCancel").visible);

            const ready = root.stateOf("ready", "apply");
            ready.impact = {
                same: true,
                findings: [],
                firewall: null,
                removed_users: [],
                session: [],
                units: {
                    state: "changes"
                },
                packages: [],
                old_size: 0,
                new_size: 0
            };
            fakeInputs.guided = ready;
            verify(findChild(testCase.page, "impactSame").visible);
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
