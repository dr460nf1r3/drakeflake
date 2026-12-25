import QtQuick
import QtTest

import "../src/qml/components"

Item {
    id: root

    FakeModel {
        id: fakeSystem

        property bool busy: false
        property int reloads: 0

        function reload(): void {
            fakeSystem.reloads += 1;
        }

        of: "SystemModel"
        helpers: ["reloads"]
    }

    Component {
        id: actionComponent

        ReloadAction {
            system: fakeSystem
        }
    }

    TestCase {
        function init(): void {
            fakeSystem.busy = false;
            fakeSystem.reloads = 0;
        }

        function test_triggerReloads(): void {
            const action = createTemporaryObject(actionComponent, root);
            action.trigger();
            compare(fakeSystem.reloads, 1);
        }

        function test_busySystemDisablesTheAction(): void {
            const action = createTemporaryObject(actionComponent, root);
            verify(action.enabled);
            fakeSystem.busy = true;
            verify(!action.enabled);
            action.trigger();
            compare(fakeSystem.reloads, 0);
        }

        name: "ReloadActionTests"
    }
}
