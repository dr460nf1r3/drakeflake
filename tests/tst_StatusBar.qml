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

        name: "StatusBar"
        when: windowShown
    }
}
