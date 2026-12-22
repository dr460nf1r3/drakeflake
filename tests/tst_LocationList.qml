import QtQuick
import QtTest

import "../src/qml/pages/optiondetails"

Item {
    id: root

    width: 600
    height: 300

    Component {
        id: listComponent

        LocationList {
            width: 500
            locations: [
                {
                    display: "configuration.nix",
                    file: "/etc/nixos/configuration.nix",
                    line: 12,
                    local: true
                },
                {
                    display: "<b>x</b> <nixpkgs>/module.nix",
                    file: "/nix/store/x/module.nix",
                    line: 3,
                    local: false
                }
            ]
        }
    }

    SignalSpy {
        id: openedSpy

        signalName: "opened"
    }

    TestCase {
        function test_returnOpensTheFocusedLocation(): void {
            const list = createTemporaryObject(listComponent, root);
            openedSpy.target = list;
            openedSpy.clear();
            keyClick(Qt.Key_Tab);
            tryVerify(() => root.Window.activeFocusItem && root.Window.activeFocusItem.text === "configuration.nix:12");
            keyClick(Qt.Key_Return);
            compare(openedSpy.count, 1);
            compare(openedSpy.signalArguments[0][0], "/etc/nixos/configuration.nix");
            compare(openedSpy.signalArguments[0][1], 12);
        }

        function test_pathsStayPlainText(): void {
            const list = createTemporaryObject(listComponent, root);
            let found = null;
            const walk = item => {
                if (item.text === "<b>x</b> <nixpkgs>/module.nix:3")
                    found = item;
                for (const child of item.children || [])
                    walk(child);
            };
            walk(list);
            verify(found !== null);
            compare(found.textFormat, Text.PlainText);
            tryVerify(() => !found.truncated, 1000, "the path is cut although the row has room: " + found.width + " of " + found.implicitWidth);
        }

        name: "LocationListTests"
        when: windowShown
    }
}
