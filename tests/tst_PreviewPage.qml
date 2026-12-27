import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages"

Item {
    id: root

    function applicationWindow(): var {
        return {
            overlay: root.Controls.Overlay.overlay
        };
    }

    width: 600
    height: 400

    FakeModel {
        id: fakeChanges

        property bool ready: true
        property int checks_pending: 0
        property int checks_failed: 0

        signal changed

        function preview_files(): var {
            return fakeChanges.like("preview_files", {
                files: [
                    {
                        file: "/flake/drakeflake.nix",
                        text: "{ }"
                    },
                    {
                        file: "/flake/drakeflake/networking.nix",
                        text: "{ }"
                    }
                ],
                error: ""
            });
        }

        of: "ChangeModel"
    }

    FakeModel {
        id: fakeSystem

        property bool target_ready: true
        property bool running: false
        property var capabilities: like("capabilities", {
            apply: ["save", "build", "switch", "boot"],
            review: ["switch", "boot"]
        })

        of: "SystemModel"
    }

    FakeApp {
        id: fakeApp

        property var applied: []

        function reviewApply(mode: string): void {
            fakeApp.applied = fakeApp.applied.concat(["review " + mode]);
        }

        function startApply(mode: string): void {
            fakeApp.applied = fakeApp.applied.concat([mode]);
        }

        pageStack: ({
                removePage: page => fakeApp.show(["closed"])
            })
        changeModel: fakeChanges
        systemModel: fakeSystem
    }

    Component {
        id: pageComponent

        PreviewPage {
            app: fakeApp
            anchors.fill: parent
        }
    }

    TestCase {
        function init(): void {
            fakeChanges.ready = true;
            fakeChanges.checks_pending = 0;
            fakeChanges.checks_failed = 0;
            fakeSystem.running = false;
            fakeApp.applied = [];
            fakeApp.shown = [];
        }

        function test_theSecondHalfOfADoubleClickDoesNotApply(): void {
            const page = createTemporaryObject(pageComponent, root);
            const apply = page.actions.find(action => action.objectName === "previewApply");
            apply.trigger();
            compare(fakeApp.applied, []);
            wait(Application.styleHints.mouseDoubleClickInterval);
            tryVerify(() => {
                if (fakeApp.applied.length === 0)
                    apply.trigger();
                return fakeApp.applied.length > 0;
            });
            compare(fakeApp.applied, ["review switch"]);
        }

        function test_eachWayToApplyIsStarted_data(): var {
            return [
                {
                    tag: "switch",
                    ask: false,
                    applied: "switch"
                },
                {
                    tag: "boot",
                    ask: true,
                    applied: "review boot"
                },
                {
                    tag: "build",
                    ask: true,
                    applied: "build"
                },
                {
                    tag: "save",
                    ask: true,
                    applied: "save"
                }
            ];
        }

        function test_eachWayToApplyIsStarted(data: var): void {
            const page = createTemporaryObject(pageComponent, root);
            const picker = findChild(page, "applyMode");
            compare(picker.options.map(option => option.value), ["switch", "boot", "build", "save"]);
            picker.picked(data.tag);
            findChild(page, "askFirst").checked = data.ask;
            compare(findChild(page, "modeHint").text, picker.options.find(option => option.value === data.tag).hint);
            page.start();
            compare(fakeApp.applied, [data.applied]);
            compare(fakeApp.shownOf("closed").length, data.tag === "save" ? 1 : 0);
        }

        function test_everyFileHasItsHeading(): void {
            const page = createTemporaryObject(pageComponent, root);
            const headings = [];
            const collect = item => {
                if (item.objectName === "previewFile")
                    headings.push(item.text);
                Array.from(item.children).forEach(collect);
            };
            collect(page.contentItem);
            compare(headings, ["/flake/drakeflake.nix", "/flake/drakeflake/networking.nix"]);
        }

        function test_applyNeedsWhatTheChangesPageNeeds(): void {
            const page = createTemporaryObject(pageComponent, root);
            const apply = page.actions.find(action => action.objectName === "previewApply");
            verify(apply.visible);
            verify(apply.enabled);

            fakeChanges.ready = false;
            verify(!apply.enabled, "nothing is staged");
            fakeChanges.ready = true;
            fakeChanges.checks_failed = 1;
            verify(!apply.enabled, "a check failed");
            fakeChanges.checks_failed = 0;
            fakeSystem.running = true;
            verify(!apply.enabled, "an operation runs");
        }

        name: "PreviewPage"
        when: windowShown
    }
}
