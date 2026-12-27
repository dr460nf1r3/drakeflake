pragma ComponentBehavior: Bound

import QtQuick
import QtTest

import "../src/qml/pages/changes"

Item {
    id: root

    width: 600
    height: 400

    FakeApp {
        id: fakeApp

        systemModel: FakeModel {
            id: fakeSystem

            property bool running: false
            property string operation: ""
            property string last_result: ""
            property string unapplied: ""

            of: "SystemModel"
        }
        changeModel: FakeModel {
            id: fakeChanges

            property int count: 0

            of: "ChangeModel"
        }
    }

    Component {
        id: messageComponent

        SaveOutcome {
            app: fakeApp
            width: root.width
        }
    }

    TestCase {
        function run(operation: string, result: string): void {
            fakeSystem.operation = operation;
            fakeSystem.running = true;
            fakeSystem.last_result = result;
            fakeSystem.running = false;
            fakeSystem.operation = "";
        }

        function test_onlyASaveIsReported(): void {
            const message = createTemporaryObject(messageComponent, root);
            run("apply", "failed");
            compare(message.result, "");
            run("save", "ok");
            compare(message.result, "ok");
            run("save", "failed");
            compare(message.result, "failed");
            message.actions.find(action => action.objectName === "saveConsole").trigger();
            compare(fakeApp.section, "log");
        }

        function test_theNextChangeEndsIt(): void {
            const message = createTemporaryObject(messageComponent, root);
            run("save", "ok");
            verify(message.visible);
            fakeChanges.count = 1;
            compare(message.result, "");

            run("save", "failed");
            fakeChanges.count = 0;
            compare(message.result, "");
        }

        function test_whatIsNotAppliedSaysMore(): void {
            const message = createTemporaryObject(messageComponent, root);
            run("save", "ok");
            fakeSystem.unapplied = "saved";
            verify(!message.visible);
            fakeSystem.unapplied = "";
        }

        name: "SaveOutcome"
        when: windowShown
    }
}
