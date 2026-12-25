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

    SignalSpy {
        id: changeSpy

        signalName: "changeRequested"
    }

    SignalSpy {
        id: expressionSpy

        signalName: "expressionRequested"
    }

    SignalSpy {
        id: removalSpy

        signalName: "removalRequested"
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

        function test_aFileOfTheFlakeCanBeChangedOrSaysWhyNot(): void {
            const list = createTemporaryObject(listComponent, root);
            const change = findChild(list, "changeInFile");
            verify(!change.visible);

            const place = (refusal, generated) => ({
                        "/etc/nixos/configuration.nix": {
                            input: "5",
                            refusal: refusal,
                            expression: null,
                            removalRefusal: refusal || null,
                            generated: generated
                        }
                    });
            list.places = place("A <b>condition</b>.", false);
            verify(change.visible && !change.enabled);
            compare(findChild(list, "changeRefusal").text, "A <b>condition</b>.");

            list.places = place("Generated.", true);
            verify(!change.visible);
            verify(!findChild(list, "changeRefusal").visible);

            list.places = place("", false);
            changeSpy.target = list;
            change.clicked();
            compare(changeSpy.signalArguments[0][1], "5");
        }

        function test_anExpressionIsEditedAsText(): void {
            const list = createTemporaryObject(listComponent, root);
            const place = removalRefusal => ({
                        "/etc/nixos/configuration.nix": {
                            input: "",
                            refusal: "The value depends on a condition.",
                            expression: "lib.mkIf x 1",
                            removalRefusal: removalRefusal,
                            generated: false
                        }
                    });
            const edit = findChild(list, "editExpression");
            const remove = findChild(list, "removeFromFile");
            verify(!edit.visible && !remove.visible);

            list.places = place(null);
            verify(edit.visible && edit.enabled);
            verify(!findChild(list, "changeInFile").visible);
            verify(!findChild(list, "changeRefusal").visible);
            expressionSpy.target = list;
            edit.clicked();
            compare(expressionSpy.signalArguments[0][1], "lib.mkIf x 1");

            verify(remove.visible && remove.enabled);
            removalSpy.target = list;
            remove.clicked();
            compare(removalSpy.signalArguments[0][0].line, 12);

            list.places = place("Not here.");
            verify(!remove.enabled);
            compare(findChild(list, "changeRefusal").text, "Not here.");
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
