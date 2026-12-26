import QtQuick
import QtTest

import "../src/qml/main"

Item {
    id: root

    width: 800
    height: 100

    FakeModel {
        id: fakeSystem

        property bool busy: true
        property bool running: false
        property string operation: ""
        property string activity: "one\ntwo"
        property string target_error: ""
        property string host: "alpha"
        property string flake: "/etc/nixos"
        property int cancels: 0

        function cancel(): void {
            fakeSystem.cancels++;
        }

        of: "SystemModel"
        helpers: ["cancels"]
    }

    Component {
        id: barComponent

        StatusBar {
            system: fakeSystem
            consoleShown: false
            contentX: 0
            windowWidth: root.width
            width: root.width
        }
    }

    TestCase {
        function test_theRunningOperationIsNamedAndCanBeCancelled(): void {
            fakeSystem.running = false;
            fakeSystem.busy = true;
            const bar = createTemporaryObject(barComponent, root);
            const text = findChild(bar, "statusText");
            const cancel = findChild(bar, "cancelOperation");
            compare(text.text, "one  ·  two");
            verify(!cancel.visible);

            fakeSystem.operation = "update-lock";
            fakeSystem.running = true;
            compare(text.text, "Updating the inputs…");
            verify(cancel.visible);
            cancel.clicked();
            compare(fakeSystem.cancels, 1);
        }

        function test_theBarStaysAndNamesTheTargetWhenNothingRuns(): void {
            fakeSystem.running = false;
            fakeSystem.busy = true;
            const bar = createTemporaryObject(barComponent, root);
            const height = bar.height;
            verify(height > 0);
            fakeSystem.busy = false;
            compare(bar.height, height);
            compare(findChild(bar, "statusText").text, "alpha  ·  /etc/nixos");
            verify(!findChild(bar, "statusSpinner").visible);
            fakeSystem.running = true;
            compare(bar.height, height);
            fakeSystem.running = false;
        }

        function test_aPageWithItsOwnCancelHasTheOnlyOne(): void {
            fakeSystem.running = true;
            const bar = createTemporaryObject(barComponent, root, {
                pageCancels: true
            });
            verify(!findChild(bar, "cancelOperation").visible);
            fakeSystem.running = false;
        }

        name: "StatusBar"
        when: windowShown
    }
}
