pragma ComponentBehavior: Bound

import QtQuick
import QtTest

import "../src/qml/components"

Item {
    id: root

    width: 600
    height: 400

    FakeApp {
        id: fakeApp

        rescueModel: FakeModel {
            id: fakeRescue

            property bool active: true
            property var state: null

            of: "RescueModel"
        }
        systemModel: FakeModel {
            id: fakeSystem

            property bool running: false
            property bool can_restore: false
            property string last_result: ""
            property string unapplied: ""
            property string apply_stop: ""

            of: "SystemModel"
        }
    }

    Component {
        id: messageComponent

        UnappliedMessage {
            app: fakeApp
            width: root.width
        }
    }

    TestCase {
        function offered(message: var): var {
            return message.actions.filter(action => action.visible).map(action => action.objectName);
        }

        function init(): void {
            fakeSystem.unapplied = "";
            fakeSystem.last_result = "";
            fakeSystem.can_restore = false;
        }

        function test_aFailedApplyLeadsToItsOutput(): void {
            const message = createTemporaryObject(messageComponent, root);
            verify(!message.visible);

            fakeSystem.last_result = "failed";
            fakeSystem.can_restore = true;
            fakeSystem.unapplied = "failed";
            verify(message.visible);
            compare(offered(message), ["unappliedConsole", "unappliedRestore"]);

            fakeSystem.running = true;
            verify(!message.visible);
            fakeSystem.running = false;
        }

        function test_theOverviewLeadsToTheChanges(): void {
            const message = createTemporaryObject(messageComponent, root, {
                leadsToChanges: true
            });
            fakeSystem.unapplied = "saved";
            compare(offered(message), ["unappliedChanges"]);
            message.actions[0].trigger();
            compare(fakeApp.section, "changes");
        }

        function test_anOlderStartIsExplainedOnce(): void {
            const message = createTemporaryObject(messageComponent, root, {
                leadsToChanges: true
            });
            fakeSystem.unapplied = "next-boot";
            verify(message.visible);
            const start = asked => fakeRescue.like("state", {
                    asked: asked
                });
            fakeRescue.state = start(true);
            verify(message.visible);
            fakeRescue.state = start(false);
            verify(!message.visible);
            fakeRescue.active = false;
            verify(message.visible);
            fakeRescue.active = true;
            fakeSystem.unapplied = "until-reboot";
            verify(message.visible);
            fakeRescue.state = null;
        }

        name: "UnappliedMessage"
        when: windowShown
    }
}
