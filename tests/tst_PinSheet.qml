import QtQuick
import QtTest

import "../src/qml/pages/pins"
import "../src/qml/pages/pins/sources.js" as Sources

Item {
    id: root

    width: 1000
    height: 900

    FakePins {
        id: fakePins
    }

    Component {
        id: sheetComponent

        PinSheet {
            pins: fakePins
        }
    }

    TestCase {
        function init(): void {
            fakePins.reset();
        }

        function pull(state: string): var {
            return {
                number: 605218,
                state: state
            };
        }

        function answer(attr: string): void {
            fakePins.job = "";
            fakePins.found = {
                attr: attr,
                label: "nixpkgs #605218",
                version: "2.12.3",
                rev: "1111111111111111111111111111111111111111",
                date: 1577836800
            };
        }

        function field(sheet: var, name: string): var {
            return findChild(sheet.contentItem, name);
        }

        function test_aPullRequestSuggestsItsPackages(): void {
            const sheet = createTemporaryObject(sheetComponent, root);
            sheet.showPull(pull("open"));
            tryCompare(sheet, "opened", true);
            verify(field(sheet, "pinUnreviewed").visible);
            verify(!sheet.canLookUp);

            sheet.suggested = {
                number: 1,
                names: ["other"]
            };
            compare(sheet.attr, "");
            sheet.suggested = {
                number: 605218,
                names: ["hello", "jq"]
            };
            compare(sheet.attr, "hello");

            sheet.lookUp();
            compare(fakePins.calls, ["look_up hello pull:605218"]);
            answer("hello");
            verify(field(sheet, "pinFound").visible);
            field(sheet, "pinNote").text = "fixes a crash";
            sheet.stage();
            compare(fakePins.calls[1], "take fixes a crash");
            tryCompare(sheet, "opened", false);
        }

        function test_aMergedPullRequestHasNoWarning(): void {
            const sheet = createTemporaryObject(sheetComponent, root);
            sheet.showPull(pull("merged"));
            tryCompare(sheet, "opened", true);
            verify(!field(sheet, "pinUnreviewed").visible);
        }

        function test_anotherChannelDropsTheAnswer(): void {
            const sheet = createTemporaryObject(sheetComponent, root);
            sheet.showPackage("hello");
            tryCompare(sheet, "opened", true);
            compare(sheet.source, "channel:nixos-unstable");
            answer("hello");
            field(sheet, "pinChannel").picked("channel:master");
            compare(fakePins.found, null);
            compare(sheet.source, "channel:master");
        }

        function test_aRevisionWarnsAboutForks(): void {
            const sheet = createTemporaryObject(sheetComponent, root);
            sheet.showPackage("hello");
            tryCompare(sheet, "opened", true);
            sheet.choice = Sources.other;
            verify(!sheet.canLookUp);
            field(sheet, "pinOther").text = "nixos-26.05";
            compare(sheet.source, "channel:nixos-26.05");
            verify(!field(sheet, "pinFork").visible);
            field(sheet, "pinOther").text = "A".repeat(40);
            compare(sheet.source, "revision:" + "a".repeat(40));
            verify(field(sheet, "pinFork").visible);
        }

        function test_anErrorOfAnotherPageStaysThere(): void {
            const sheet = createTemporaryObject(sheetComponent, root);
            sheet.showPackage("hello");
            tryCompare(sheet, "opened", true);
            fakePins.error = "There is no package.";
            fakePins.failed = "check";
            verify(!field(sheet, "pinError").visible);
            fakePins.failed = "look-up";
            verify(field(sheet, "pinError").visible);
        }

        function test_anotherJobIsNamedWhileItRuns(): void {
            const sheet = createTemporaryObject(sheetComponent, root);
            sheet.showPackage("hello");
            tryCompare(sheet, "opened", true);
            const message = field(sheet, "pinBusy");
            verify(!message.visible);
            fakePins.job = "check";
            verify(message.visible && !sheet.canLookUp);
            fakePins.job = "look-up";
            verify(!message.visible);
        }

        function test_stableChannel_data(): var {
            return [
                {
                    tag: "winter",
                    date: new Date(2026, 11, 24),
                    linux: "nixos-26.11",
                    darwin: "nixpkgs-26.11-darwin"
                },
                {
                    tag: "spring",
                    date: new Date(2027, 2, 1),
                    linux: "nixos-26.11",
                    darwin: "nixpkgs-26.11-darwin"
                },
                {
                    tag: "summer",
                    date: new Date(2027, 5, 1),
                    linux: "nixos-27.05",
                    darwin: "nixpkgs-27.05-darwin"
                }
            ];
        }

        function test_stableChannel(data: var): void {
            compare(Sources.stableChannel(data.date, false), data.linux);
            compare(Sources.stableChannel(data.date, true), data.darwin);
        }

        name: "PinSheet"
        when: windowShown
    }
}
