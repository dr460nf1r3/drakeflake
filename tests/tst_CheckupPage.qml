import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    property var places: []

    width: 800
    height: 600

    FakeModel {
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
        property int searches: 0
        property var useless: fakeModel.like("useless", {
            searching: false,
            searched: false,
            notes: []
        })
        property int applied: 0
        property int dropped: 0
        property var rows: fakeModel.like("rows", [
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
            },
            {
                id: "4",
                kind: "useless",
                file: "b.nix",
                path: "/flake/b.nix",
                line: 9,
                text: "a.%2",
                other: {
                    reason: "twice",
                    files: "a.nix",
                    comment: "goes",
                    refusal: ""
                },
                fixable: true
            }
        ])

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

        function search_useless(): void {
            fakeModel.searches++;
        }

        function apply_plan(): void {
            fakeModel.applied++;
        }

        function drop_plan(): void {
            fakeModel.dropped++;
        }

        of: "CheckupModel"
        helpers: ["loads", "planned", "searches", "applied", "dropped"]
    }

    QtObject {
        id: fakeStack

        property int currentIndex: 0
        property var pages: []

        function push(page: var): void {
            fakeStack.pages = [page];
        }

        function removePage(page: var): void {
            fakeStack.pages = [];
            page.destroy();
        }
    }

    FakeApp {
        id: fakeApp

        checkupModel: fakeModel
        pageStack: fakeStack
        pageParent: root

        systemModel: FakeModel {
            property bool running: false
            property bool target_ready: true

            of: "SystemModel"
        }
        optionModel: FakeModel {
            function open_in_editor(file: string, line: int): void {
                root.places = [file, line];
            }

            of: "OptionModel"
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
            fakeModel.useless = {
                searching: false,
                searched: false,
                notes: []
            };
            testCase.page = createTemporaryObject(pageComponent, root);
            tryVerify(() => findChild(testCase.page, "findingFix") !== null);
        }

        function test_only_shown_findings_are_fixed(): void {
            action(testCase.page, "checkupFixAll").trigger();
            compare(fakeModel.planned, ["0", "2", "4"]);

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
            mouseClick(place, 5, place.height / 2);
            compare(root.places, ["/flake/flake.nix", 3]);
        }

        function test_theFixIsRightOfTheFinding(): void {
            const fix = findChild(testCase.page, "findingFix");
            const place = findChild(testCase.page, "findingPlace");
            const text = findChild(testCase.page, "findingText");
            verify(fix.mapToItem(root, 0, 0).x >= place.mapToItem(root, place.width, 0).x);
            verify(fix.mapToItem(root, 0, 0).y < text.mapToItem(root, 0, text.height).y);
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
            compare(fakeApp.shownOf("package"), ["statix"]);
        }

        function test_a_setting_without_effect_says_why(): void {
            testCase.page.kind = "useless";
            tryVerify(() => findChild(testCase.page, "findingKind").text === "no effect");
            compare(findChild(testCase.page, "findingText").text, "a.%2 is the same without this setting, because of a.nix.");
            verify(findChild(testCase.page, "findingComment").visible);
        }

        function test_a_file_that_cannot_be_written_says_so(): void {
            const rows = fakeModel.rows;
            const locked = Object.assign({}, rows[4], {
                fixable: false
            });
            locked.other = Object.assign({}, locked.other, {
                refusal: "You are not allowed to write b.nix."
            });
            fakeModel.rows = [locked];

            tryVerify(() => findChild(testCase.page, "findingComment").text === locked.other.refusal);
            verify(findChild(testCase.page, "findingFix").visible);
            verify(!findChild(testCase.page, "findingFix").enabled);
            fakeModel.rows = rows;
        }

        function test_the_search_starts_and_stops(): void {
            const rows = fakeModel.rows;
            const search = action(testCase.page, "checkupUseless");
            const placeholder = findChild(testCase.page, "checkupPlaceholder");
            fakeModel.rows = rows.filter(row => row.kind !== "useless");

            search.trigger();
            compare(fakeModel.searches, 1);
            compare(testCase.page.kind, "useless");
            tryCompare(placeholder, "text", "Not searched yet");

            fakeModel.useless = {
                searching: true,
                searched: false,
                notes: []
            };
            compare(search.text, "Stop Searching");
            verify(placeholder.busy);

            fakeModel.useless = {
                searching: false,
                searched: true,
                notes: []
            };
            compare(placeholder.text, "Nothing of this kind");
            fakeModel.rows = rows;
        }

        function test_the_review_names_the_settings_that_stay(): void {
            testCase.page.reviewFixes(["4"]);
            const review = fakeStack.pages[0];
            verify(review.proves);
            fakeModel.plan = [
                {
                    file: "b.nix",
                    diff: "",
                    more: 0
                }
            ];
            fakeModel.planning = false;
            verify(!findChild(review, "reviewNotes").visible);

            fakeModel.useless = {
                searching: false,
                searched: true,
                notes: ["<b>x</b> stays."]
            };
            tryVerify(() => findChild(review, "reviewNotes").visible);
            verify(findChild(review, "reviewNotes").text.includes("&lt;b&gt;"));
        }

        function test_the_review_applies_or_drops_the_plan(): void {
            testCase.page.reviewFixes(["0"]);
            const review = fakeStack.pages[0];
            verify(!action(review, "applyChanges").visible);

            fakeModel.plan = [
                {
                    file: "flake.nix",
                    diff: "@@ -1 +1 @@\n-a\n+b",
                    more: 3
                }
            ];
            fakeModel.planning = false;
            compare(action(review, "applyChanges").text, "Change 1 File");
            tryVerify(() => findChild(review, "changedFile") !== null);
            compare(findChild(review, "changedFile").text, "flake.nix");
            verify(findChild(review, "moreLines").visible);

            action(review, "applyChanges").trigger();
            compare(fakeModel.applied, 1);
            compare(fakeStack.pages.length, 0);
        }

        name: "CheckupPage"
        when: windowShown
    }
}
