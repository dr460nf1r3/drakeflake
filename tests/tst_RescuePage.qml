import QtQuick
import QtTest

import "../src/qml/pages/generations"

Item {
    id: root

    width: 900
    height: 900

    FakeRescue {
        id: fakeRescue
    }

    QtObject {
        id: fakeStack

        property var pushed: []
        property int currentIndex: 0
        readonly property int depth: fakeStack.pushed.length + 1

        function push(page: var): void {
            fakeStack.pushed = fakeStack.pushed.concat(page);
        }

        function removePage(page: var): void {
            fakeStack.pushed = fakeStack.pushed.filter(each => each !== page);
        }
    }

    FakeApp {
        id: fakeApp

        rescueModel: fakeRescue
        pageStack: fakeStack
        pageParent: root

        systemModel: FakeModel {
            id: fakeSystem

            property bool running: false
            property string operation: ""
            property bool target_ready: true
            property var capabilities: fakeSystem.like("capabilities", {
                whole_system: true,
                rebuild: ["build", "guard", "switch"]
            })
            property var calls: []

            function generation_action(id: int, action: string): void {
                fakeSystem.calls = fakeSystem.calls.concat([[id, action]]);
            }

            function rebuild(mode: string): string {
                fakeSystem.calls = fakeSystem.calls.concat([[0, mode]]);
                return "";
            }

            of: "SystemModel"
            helpers: ["calls"]
        }
    }

    Component {
        id: pageComponent

        RescuePage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        id: testCase

        function create(): var {
            return createTemporaryObject(pageComponent, root);
        }

        function action(item: var, name: string): var {
            return item.actions.find(action => action.objectName === name);
        }

        function init(): void {
            fakeRescue.start([true]);
            fakeStack.pushed = [];
            fakeApp.shown = [];
            fakeSystem.calls = [];
            fakeSystem.running = false;
            fakeSystem.operation = "";
        }

        function cleanup(): void {
            for (const page of fakeStack.pushed)
                page.destroy();
        }

        function test_theOlderGenerationIsKeptOnRequest(): void {
            const page = create();
            const keep = action(page, "rescueKeep");
            compare(keep.text, "Keep Using 41");
            keep.trigger();
            compare(fakeSystem.calls, [[41, "boot"]]);

            fakeSystem.running = true;
            fakeSystem.operation = "generation";
            verify(!keep.enabled);
            verify(findChild(page, "rescueWorking").visible);
        }

        function test_theOffersFollowTheSaves_data(): var {
            return [
                {
                    tag: "one save",
                    saves: [true],
                    last: true,
                    all: false
                },
                {
                    tag: "several",
                    saves: [true, false],
                    last: true,
                    all: true
                },
                {
                    tag: "none in the default",
                    saves: [false],
                    last: false,
                    all: true
                },
                {
                    tag: "no record",
                    saves: [],
                    last: false,
                    all: false
                }
            ];
        }

        function test_theOffersFollowTheSaves(data: var): void {
            fakeRescue.start(data.saves);
            const page = create();
            compare(action(page, "rescueUndoLast").visible, data.last);
            compare(action(page, "rescueUndoAll").visible, data.all);
            compare(findChild(page, "rescueNoRecord").visible, data.saves.length === 0);
        }

        function test_theTextOfACommitIsPlain(): void {
            const subject = findChild(create(), "rescueSubject");
            compare(subject.text, "<b>save</b>");
            compare(subject.textFormat, Text.PlainText);
        }

        function test_theUndoStartsAfterTheReview(): void {
            const page = create();
            action(page, "rescueUndoLast").trigger();
            verify(fakeRescue.calls.includes("review false"));
            compare(fakeStack.pushed.length, 1);

            const review = fakeStack.pushed[0];
            fakeRescue.review = fakeRescue.like("review", [
                {
                    file: "flake.nix",
                    diff: "-a\n+b",
                    more: 0
                }
            ]);
            verify(findChild(review, "commitNote").text.startsWith("Generation 41 becomes the default"));
            verify(!fakeRescue.calls.includes("undo"));
            action(review, "applyChanges").trigger();
            verify(fakeRescue.calls.includes("undo"));
            compare(fakeStack.pushed, []);
            review.destroy();
        }

        function test_aRefusedUndoSaysWhy(): void {
            action(create(), "rescueUndoLast").trigger();
            const review = fakeStack.pushed[0];
            fakeRescue.refusal = "flake.nix has <b>changes</b>";
            verify(!action(review, "applyChanges").visible);
            verify(findChild(review, "reviewPlaceholder").explanation.includes("&lt;b&gt;"));
        }

        function test_theUndoIsFollowedByABuild(): void {
            const page = create();
            fakeRescue.undone = true;
            fakeRescue.active = false;
            const done = findChild(page, "rescueUndone");
            verify(done.visible);
            verify(!action(page, "rescueUndoLast").visible);
            action(done, "rescueTestBuild").trigger();
            action(done, "rescueRebuild").trigger();
            compare(fakeSystem.calls, [[0, "build"], [0, "switch"]]);
            compare(fakeApp.section, "log");
        }

        function test_theUndoIsStillOfferedAfterKeepUsing(): void {
            const page = create();
            fakeRescue.active = false;
            verify(!action(page, "rescueKeep").visible);
            verify(action(page, "rescueUndoLast").visible);
        }

        function test_aProblemIsShownAsText(): void {
            const page = create();
            fakeRescue.problem = "conflict in <b>a.nix</b>";
            const message = findChild(page, "rescueProblem");
            verify(message.visible);
            verify(message.text.includes("&lt;b&gt;a.nix"));
        }

        name: "RescuePage"
        when: windowShown
    }
}
