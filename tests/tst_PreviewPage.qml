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

    QtObject {
        id: fakeChanges

        property bool ready: true
        property int checks_pending: 0
        property int checks_failed: 0

        signal changed

        function preview(): string {
            return "{ }";
        }
    }

    QtObject {
        id: fakeSystem

        property bool target_ready: true
        property bool running: false
    }

    QtObject {
        id: fakeApp

        readonly property var changeModel: fakeChanges
        readonly property var systemModel: fakeSystem
        readonly property var pageStack: null
        readonly property string highlightTheme: ""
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
