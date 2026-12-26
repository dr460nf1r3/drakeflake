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
            id: customise

            property int revision: 0
            property var vanished: like("vanished", {})
            property var found: ({})
            property var used: []

            function caught_up(): var {
                return customise.found;
            }

            function use_nixpkgs_version(attr: string): void {
                customise.used = customise.used.concat([attr]);
            }

            of: "CustomiseModel"
            helpers: ["found", "used"]
        }
        changeModel: FakeModel {
            property int revision: 0

            of: "ChangeModel"
        }
    }

    CustomisedNotices {
        id: notices

        app: fakeApp
        width: root.width
    }

    CaughtUpNotice {
        id: single

        app: fakeApp
        attr: "btop"
        width: root.width
    }

    TestCase {
        function show(found: var): void {
            fakeApp.customiseModel.found = found;
            fakeApp.customiseModel.revision++;
        }

        function versions(own: string, nixpkgs: string): var {
            return {
                own: own,
                nixpkgs: nixpkgs
            };
        }

        function test_nixpkgs_caught_up(): void {
            const all = findChild(notices, "caughtUpNotice");
            verify(!notices.visible && !single.visible);

            show({
                btop: versions("1.4.8", "1.5.0"),
                waybar: versions("0.13", "0.13")
            });
            verify(notices.visible && all.visible);
            verify(all.text.includes("btop 1.5.0") && all.text.includes("1.4.8"));
            compare(Array.from(all.actions).map(action => action.text), ["Use btop of nixpkgs", "Use waybar of nixpkgs"]);
            compare(single.names, ["btop"]);
            single.actions[0].trigger();
            compare(fakeApp.customiseModel.used, ["btop"]);

            fakeApp.customiseModel.found = {};
            fakeApp.changeModel.revision++;
            verify(!notices.visible && !single.visible);
        }

        name: "CaughtUpNotice"
        when: windowShown
    }
}
