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

        of: "SystemModel"
    }

    FakeApp {
        id: fakeApp

        property var applied: []

        function reviewApply(mode: string): void {
            fakeApp.applied = fakeApp.applied.concat([mode]);
        }

        changeModel: fakeChanges
        systemModel: fakeSystem
    }

    Component {
        id: pageComponent

        PreviewPage {
            app: fakeApp
            pendingMode: "switch"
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
            compare(fakeApp.applied, ["switch"]);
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
