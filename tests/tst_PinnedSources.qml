import QtQuick
import QtTest

import "../src/qml/pages/pins"
import "../src/qml/pages/pins/sources.js" as Sources

Item {
    id: root

    width: 900
    height: 700

    FakePins {
        id: fakePins
    }

    FakeModel {
        id: fakeChanges

        property int revision: 0
        property var sources: []
        property var calls: []

        function source_list(): var {
            return fakeChanges.like("source_list", fakeChanges.sources);
        }

        function stage_package(attr: string, add: bool): string {
            fakeChanges.calls = fakeChanges.calls.concat([attr + " " + add]);
            return "";
        }

        function stage_module_removal(path: string): void {
            fakeChanges.calls = fakeChanges.calls.concat([path]);
        }

        of: "ChangeModel"
        helpers: ["sources", "calls"]
    }

    FakeApp {
        id: fakeApp

        pinsModel: fakePins
        changeModel: fakeChanges
    }

    Component {
        id: sectionComponent

        PinnedSources {
            width: root.width
            app: fakeApp
        }
    }

    TestCase {
        function source(key: string, packages: var, modules: var): var {
            return {
                key: key,
                label: key,
                rev: "1".repeat(40),
                date: 1577836800,
                url: "https://github.com/NixOS/nixpkgs",
                fixed: key.startsWith("revision:"),
                packages: packages,
                modules: modules
            };
        }

        function init(): void {
            fakePins.reset();
            fakeChanges.calls = [];
            fakeChanges.sources = [source("pull:7", [
                    {
                        name: "hello",
                        note: "<b>fix</b>"
                    }
                ], [])];
        }

        function test_hiddenWithoutPins(): void {
            fakeChanges.sources = [];
            verify(!createTemporaryObject(sectionComponent, root).visible);
        }

        function test_aNewerCommitIsNamed(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const tag = findChild(section, "sourceState");
            const label = findChild(section, "sourcePackage");
            verify(!tag.visible);
            compare(label.text, "hello: <b>fix</b>");
            compare(label.textFormat, Text.PlainText);

            fakePins.newest = {
                "pull:7": "2".repeat(40)
            };
            compare(tag.text, "update available");
            fakePins.newest = {
                "pull:7": "1".repeat(40)
            };
            compare(tag.text, "up to date");
        }

        function test_removeTakesEverythingFromTheSource(): void {
            fakeChanges.sources = [source("hardware", [
                    {
                        name: "a",
                        note: ""
                    }
                ], ["lenovo/thinkpad/t480"])];
            const section = createTemporaryObject(sectionComponent, root);
            findChild(section, "removeSource").clicked();
            compare(fakeChanges.calls, ["a false", "lenovo/thinkpad/t480"]);
        }

        function test_aFixedRevisionHasNoUpdate(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const update = findChild(section, "updateSource");
            verify(update.visible);
            update.clicked();
            compare(fakePins.calls, ["update pull:7"]);

            fakeChanges.sources = [source("revision:" + "1".repeat(40), [], [])];
            fakeChanges.revision += 1;
            verify(!findChild(section, "updateSource").visible);
        }

        function test_onlyItsOwnErrorsShow(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const message = findChild(section, "pinsMessage");
            fakePins.error = "No answer.";
            fakePins.failed = "look-up";
            verify(!message.visible);
            fakePins.failed = "update";
            verify(message.visible);
        }

        function test_anEscapedAddressStays(): void {
            const text = Sources.revision(Object.assign(source("alpha", [], []), {
                url: "https://example.org/a%2Bb"
            }));
            verify(text.includes("https://example.org/a%2Bb"), text);
        }

        name: "PinnedSources"
        when: windowShown
    }
}
