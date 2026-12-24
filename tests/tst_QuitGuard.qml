import QtQuick
import QtTest

import "../src/qml/main"

Item {
    id: root

    width: 600
    height: 400

    QtObject {
        id: fakeSystem

        property bool running: false
        property string operation: ""
        property int cancels: 0

        signal state_changed

        function cancel(): void {
            fakeSystem.cancels += 1;
        }
    }

    QtObject {
        id: fakeApp

        property QtObject systemModel: fakeSystem
        property int closes: 0

        function close(): void {
            fakeApp.closes += 1;
        }
    }

    Component {
        id: guardComponent

        QuitGuard {
            app: fakeApp
            anchors.fill: parent
        }
    }

    TestCase {
        function init(): void {
            fakeSystem.running = false;
            fakeSystem.cancels = 0;
            fakeApp.closes = 0;
        }

        function test_idleCloseIsAccepted(): void {
            const guard = createTemporaryObject(guardComponent, root);
            const close = {
                accepted: true
            };
            guard.intercept(close);
            verify(close.accepted);
            verify(!guard.dialog.visible);
        }

        function test_theQuestionNamesWhatRuns(): void {
            fakeSystem.running = true;
            fakeSystem.operation = "vm";
            const guard = createTemporaryObject(guardComponent, root);
            compare(guard.dialog.title, "Quit while the VM runs?");
            compare(guard.dialog.subtitle, "The VM is turned off.");
            fakeSystem.operation = "";
        }

        function test_fleetMaintenanceHasItsOwnQuestion(): void {
            fakeSystem.running = true;
            fakeSystem.operation = "fleet-upkeep";
            const guard = createTemporaryObject(guardComponent, root);
            compare(guard.dialog.title, "Quit while nodes restart or collect garbage?");
            fakeSystem.operation = "";
        }

        function test_busyCloseIsRefusedAndAsks(): void {
            fakeSystem.running = true;
            const guard = createTemporaryObject(guardComponent, root);
            const close = {
                accepted: true
            };
            guard.intercept(close);
            verify(!close.accepted);
            tryCompare(guard.dialog, "visible", true);
        }

        function test_quitCancelsAndClosesOnceStopped(): void {
            fakeSystem.running = true;
            const guard = createTemporaryObject(guardComponent, root);
            guard.quit();
            compare(fakeSystem.cancels, 1);
            compare(fakeApp.closes, 0);

            fakeSystem.state_changed();
            compare(fakeApp.closes, 0);

            fakeSystem.running = false;
            fakeSystem.state_changed();
            compare(fakeApp.closes, 1);

            const close = {
                accepted: true
            };
            fakeSystem.running = true;
            guard.intercept(close);
            verify(close.accepted, "the confirmed quit was refused");
        }

        function test_keepRunningClosesTheDialog(): void {
            fakeSystem.running = true;
            const guard = createTemporaryObject(guardComponent, root);
            guard.intercept({
                accepted: true
            });
            tryCompare(guard.dialog, "visible", true);
            guard.keepRunning();
            tryCompare(guard.dialog, "visible", false);
            compare(fakeSystem.cancels, 0);
        }

        function test_quitClosesAtOnceWhenTheOperationHasEnded(): void {
            fakeSystem.running = true;
            const guard = createTemporaryObject(guardComponent, root);
            guard.intercept({
                accepted: true
            });
            fakeSystem.running = false;
            guard.quit();
            compare(fakeApp.closes, 1);
            compare(fakeSystem.cancels, 0);
        }

        name: "QuitGuard"
        when: windowShown
    }
}
