import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    property var places: []
    property var shownPackages: []

    width: 800
    height: 600

    QtObject {
        id: fakeModel

        property int loads: 0
        property bool checking: false
        property bool checked: true
        property bool planning: false
        property string error: ""
        property var problems: []
        property var missing: []
        property var plan: []
        property var planned: []
        property int applied: 0
        property int dropped: 0
        property var rows: [
            {
                id: "0",
                kind: "unused",
                file: "flake.nix",
                path: "/flake/flake.nix",
                line: 3,
                text: "<b>spare</b>",
                fixable: true
            },
            {
                id: "1",
                kind: "copy",
                file: "flake.nix",
                path: "/flake/flake.nix",
                line: 5,
                text: "home/nixpkgs",
                fixable: false
            },
            {
                id: "2",
                kind: "dead",
                file: "a.nix",
                path: "/flake/a.nix",
                line: 1,
                text: "Unused",
                fixable: true
            },
            {
                id: "3",
                kind: "package",
                file: "b.nix",
                path: "/flake/b.nix",
                line: 7,
                text: "git",
                other: {
                    file: "a.nix",
                    line: 4
                },
                fixable: false
            }
        ]

        function load(): void {
            fakeModel.loads++;
        }

        function check(): void {
        }

        function cancel(): void {
        }

        function plan_fixes(ids: var): void {
            fakeModel.planned = ids;
            fakeModel.planning = true;
        }

        function apply_plan(): void {
            fakeModel.applied++;
        }

        function drop_plan(): void {
            fakeModel.dropped++;
        }
    }

    QtObject {
        id: fakeStack

        property var pages: []

        function push(page: var): void {
            fakeStack.pages = [page];
        }

        function removePage(page: var): void {
            fakeStack.pages = [];
            page.destroy();
        }
    }

    QtObject {
        id: fakeApp

        readonly property var checkupModel: fakeModel
        readonly property var pageStack: fakeStack
        readonly property bool vibrancy: false
        readonly property string highlightTheme: ""
        property QtObject systemModel: QtObject {
            property bool running: false
            property bool target_ready: true
        }
        readonly property QtObject optionModel: QtObject {
            function open_in_editor(file: string, line: int): void {
                root.places = [file, line];
            }
        }

        function createPage(component: Component, properties: var): var {
            return component.createObject(root, properties);
        }

        function showPackage(attr: string): void {
            root.shownPackages = root.shownPackages.concat([attr]);
        }
    }

    Component {
        id: pageComponent

        CheckupPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        id: testCase

        property var page: null

        function action(page: var, name: string): var {
            return page.actions.find(action => action.objectName === name);
        }

        function init(): void {
            fakeModel.planning = false;
            fakeModel.plan = [];
            fakeModel.missing = [];
            fakeModel.checked = true;
            fakeModel.error = "";
            testCase.page = createTemporaryObject(pageComponent, root);
            tryVerify(() => findChild(testCase.page, "findingFix") !== null);
        }

        function test_only_shown_findings_are_fixed(): void {
            action(testCase.page, "checkupFixAll").trigger();
            compare(fakeModel.planned, ["0", "2"]);

            testCase.page.kind = "dead";
            action(testCase.page, "checkupFixAll").trigger();
            compare(fakeModel.planned, ["2"]);

            testCase.page.kind = "copy";
            verify(!action(testCase.page, "checkupFixAll").enabled);
        }

        function test_nothing_is_fixed_while_a_program_runs(): void {
            fakeApp.systemModel.running = true;
            verify(!action(testCase.page, "checkupFixAll").enabled);
            verify(!findChild(testCase.page, "findingFix").enabled);
            fakeApp.systemModel.running = false;
        }

        function test_a_place_opens_in_the_editor(): void {
            const place = findChild(testCase.page, "findingPlace");
            compare(place.text, "flake.nix, line 3");
            place.clicked();
            compare(root.places, ["/flake/flake.nix", 3]);
        }

        function test_anotherTargetLoadsAgain(): void {
            wait(0);
            const system = fakeApp.systemModel;
            const loads = fakeModel.loads;
            system.target_ready = false;
            wait(0);
            compare(fakeModel.loads, loads);
            system.target_ready = true;
            tryCompare(fakeModel, "loads", loads + 1);

            system.target_ready = false;
            testCase.page.visible = false;
            system.target_ready = true;
            wait(0);
            compare(fakeModel.loads, loads + 1);
            testCase.page.visible = true;
            compare(fakeModel.loads, loads + 2);
        }

        function test_an_input_name_stays_text(): void {
            compare(findChild(testCase.page, "findingText").textFormat, Text.PlainText);
        }

        function test_missing_programs_lead_to_their_packages(): void {
            const note = findChild(testCase.page, "checkupMissing");
            verify(!note.visible);

            fakeModel.missing = ["statix"];
            tryVerify(() => note.visible);
            verify(note.text.startsWith("statix"));
            verify(!note.actions[0].visible);
            note.actions[1].trigger();
            compare(root.shownPackages, ["statix"]);
        }

        function test_the_review_applies_or_drops_the_plan(): void {
            testCase.page.reviewFixes(["0"]);
            const review = fakeStack.pages[0];
            verify(!action(review, "applyFixes").visible);

            fakeModel.plan = [
                {
                    file: "flake.nix",
                    diff: "@@ -1 +1 @@\n-a\n+b",
                    more: 3
                }
            ];
            fakeModel.planning = false;
            compare(action(review, "applyFixes").text, "Change 1 File");
            tryVerify(() => findChild(review, "changedFile") !== null);
            compare(findChild(review, "changedFile").text, "flake.nix");
            verify(findChild(review, "moreLines").visible);

            action(review, "applyFixes").trigger();
            compare(fakeModel.applied, 1);
            compare(fakeStack.pages.length, 0);
        }

        name: "CheckupPage"
        when: windowShown
    }
}
