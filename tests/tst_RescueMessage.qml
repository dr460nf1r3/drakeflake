import QtQuick
import QtTest

import "../src/qml/pages/generations"

Item {
    id: root

    width: 800
    height: 600

    FakeRescue {
        id: fakeRescue
    }

    FakeApp {
        id: fakeApp

        rescueModel: fakeRescue
        section: "generations"
        pageParent: root

        systemModel: FakeModel {
            property bool running: false
            property bool target_ready: true

            of: "SystemModel"
        }
    }

    Component {
        id: messageComponent

        RescueMessage {
            app: fakeApp
            owner: root
            width: root.width
        }
    }

    TestCase {
        function create(asks: bool): var {
            return createTemporaryObject(messageComponent, root, {
                asks: asks
            });
        }

        function init(): void {
            fakeRescue.start([true]);
        }

        function test_itNamesBothGenerations(): void {
            const message = create(true);
            compare(fakeRescue.calls, ["load"]);
            verify(message.visible);
            compare(message.text, "This machine started generation 41, the default is 42.");
        }

        function test_notNowHidesOnlyTheOneThatAsks(): void {
            const asking = create(true);
            const staying = create(false);
            verify(!staying.actions[1].visible);
            asking.actions[1].trigger();
            verify(fakeRescue.calls.includes("not now"));
            verify(!asking.visible);
            verify(staying.visible);
        }

        function test_itGoesOnceTheOlderGenerationIsTheDefault(): void {
            const message = create(false);
            fakeRescue.active = false;
            verify(!message.visible);
        }

        function test_nothingIsShownBeforeTheStateIsKnown(): void {
            fakeRescue.active = false;
            fakeRescue.state = null;
            verify(!create(true).visible);
        }

        name: "RescueMessage"
        when: windowShown
    }
}
