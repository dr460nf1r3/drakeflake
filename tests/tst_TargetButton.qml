import QtQuick
import QtTest

import "../src/qml/main"

Item {
    id: root

    width: 600
    height: 500

    FakeTargets {
        id: fakeTargets
    }

    FakeModel {
        id: fakeSystem

        property string flake: "/etc/nixos"
        property string host: "alpha"

        of: "SystemModel"
    }

    Component {
        id: buttonComponent

        TargetButton {
            targets: fakeTargets
            system: fakeSystem
            shortcuts: true
        }
    }

    SignalSpy {
        id: chosen

        signalName: "chosen"
    }

    SignalSpy {
        id: managed

        signalName: "manageRequested"
    }

    TestCase {
        function shown(): var {
            const button = createTemporaryObject(buttonComponent, root);
            chosen.target = button;
            managed.target = button;
            chosen.clear();
            managed.clear();
            return button;
        }

        function opened(button: var): var {
            mouseClick(button);
            tryVerify(() => button.menu.opened);
            return Array.from({
                length: button.menu.count
            }, (_, index) => button.menu.itemAt(index));
        }

        function test_theTargetsComeFirstAndTheLoadedOneIsMarked(): void {
            const items = opened(shown());
            compare(items.map(item => item.text ?? ""), ["Personal", "Servers", "", "Configure Targets"]);
            compare(items.slice(0, 2).map(item => item.checked), [true, false]);
        }

        function test_aFlakeFromTheEnvironmentIsNoSavedTarget(): void {
            fakeSystem.flake = "/other/";
            fakeSystem.host = "beta";
            const button = shown();
            compare(button.text, "beta");
            compare(opened(button).slice(0, 2).map(item => item.checked), [false, false]);
            fakeSystem.flake = "/etc/nixos/";
            fakeSystem.host = "alpha";
            compare(button.text, "Personal");
            fakeSystem.flake = "/etc/nixos";
        }

        function test_aRefusedChoiceDoesNotKeepTheMark(): void {
            const button = shown();
            mouseClick(opened(button)[1]);
            compare(chosen.signalArguments[0][0], "Servers");
            tryVerify(() => !button.menu.visible);
            wait(Application.styleHints.mouseDoubleClickInterval);
            compare(opened(button).slice(0, 2).map(item => item.checked), [true, false]);
        }

        function test_aLongNameLeavesRoomForItsKeys(): void {
            const long = {
                targets: [
                    {
                        name: "A name that is longer than any menu is wide by default",
                        flake: "/etc/nixos",
                        host: "alpha",
                        active: true
                    }
                ],
                active: "A name that is longer than any menu is wide by default"
            };
            const button = createTemporaryObject(buttonComponent, root, {
                targets: long
            });
            const entry = opened(button)[0];
            const keys = createTemporaryQmlObject("import QtQuick; TextMetrics { text: 'Ctrl+Alt+1' }", root);
            keys.font = entry.font;
            const needed = entry.implicitContentWidth + entry.leftPadding + entry.rightPadding + keys.advanceWidth;
            tryVerify(() => entry.width >= needed, 1000, entry.width + " of " + needed);
        }

        function test_theLastEntryOpensTheSettings(): void {
            mouseClick(opened(shown())[3]);
            compare(managed.count, 1);
            compare(chosen.count, 0);
        }

        function test_theKeysWorkWhileTheMenuIsClosed(): void {
            shown();
            keyClick(Qt.Key_2, Qt.ControlModifier | Qt.AltModifier);
            compare(chosen.count, 1);
            compare(chosen.signalArguments[0][0], "Servers");
        }

        function test_anAmpersandInTheNameStays(): void {
            const button = createTemporaryObject(buttonComponent, root, {
                targets: {
                    targets: [],
                    active: "R&D"
                }
            });
            compare(button.text, "R&&D");
            compare(button.Accessible.name, "Target: R&D");
        }

        name: "TargetButton"
        when: windowShown
    }
}
