import QtQuick
import QtTest

import "../src/qml/pages/customise"

Item {
    id: root

    property string shown: ""

    width: 600
    height: 200

    QtObject {
        id: fakeApp

        property var customiseModel: ({
                vanished: {}
            })

        function showPackage(attr: string): void {
            root.shown = attr;
        }
    }

    VanishedNotice {
        id: notice

        app: fakeApp
        width: root.width
    }

    TestCase {
        function test_lost_arguments_are_named(): void {
            verify(!notice.visible);
            fakeApp.customiseModel = {
                vanished: {
                    waybar: ["withOld", "withOlder"],
                    gone: null
                }
            };
            verify(notice.visible);
            verify(notice.text.includes("withOld, withOlder"));
            verify(notice.text.includes("gone is no longer in nixpkgs"));
            notice.actions[0].trigger();
            compare(root.shown, "waybar");
            compare(notice.actions[1].text, "Open gone");
            notice.actions[1].trigger();
            compare(root.shown, "gone");
            verify(notice.text.includes("<br>"));

            fakeApp.customiseModel = {
                vanished: {
                    gone: null
                }
            };
            compare(Array.from(notice.actions).map(action => action.text), ["Open gone"]);
        }

        name: "VanishedNotice"
        when: windowShown
    }
}
