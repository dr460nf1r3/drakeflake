import QtQuick
import QtTest

import "../src/qml/pages/customise"

Item {
    id: root

    width: 600
    height: 200

    FakeApp {
        id: fakeApp

        customiseModel: FakeModel {
            property var vanished: like("vanished", {})

            of: "CustomiseModel"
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
            fakeApp.customiseModel.vanished = {
                waybar: ["withOld", "withOlder"],
                gone: null
            };
            verify(notice.visible);
            verify(notice.text.includes("withOld, withOlder"));
            verify(notice.text.includes("gone is no longer in nixpkgs"));
            notice.actions[0].trigger();
            compare(fakeApp.shown, [["customise", "waybar"]]);
            compare(notice.actions[1].text, "Open gone");
            notice.actions[1].trigger();
            compare(fakeApp.shown[1], ["customise", "gone"]);
            verify(notice.text.includes("<br>"));

            fakeApp.customiseModel.vanished = {
                gone: null
            };
            compare(Array.from(notice.actions).map(action => action.text), ["Open gone"]);
        }

        name: "VanishedNotice"
        when: windowShown
    }
}
