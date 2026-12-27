import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    function row(name: string, depth: int, more: var): var {
        return Object.assign({
            path: "/nix/store/aaaa-" + name + "-1.0",
            name: name,
            version: "1.0",
            output: "",
            size: 1024,
            freed: 2048,
            system: false,
            depth: depth,
            open: false,
            next: 2,
            again: false,
            origin: "",
            unit: "",
            evidence: "",
            evidence_text: ""
        }, more);
    }

    width: 800
    height: 700

    ListModel {
        id: fakeModel

        readonly property FakeModel recorded: FakeModel {
            of: "DependenciesModel"
            fake: fakeModel
            helpers: ["calls", "note"]
        }
        property var calls: []
        property string status: "ready"
        property bool of_staged: false
        property string way: "users"
        property string wanted: "lib"
        property string target: ""
        property int revision: 0

        function note(call: var): void {
            fakeModel.calls = fakeModel.calls.concat([call.join(" ")]);
        }

        function begin(path: string): void {
            fakeModel.note(["begin", path]);
        }

        function begin_named(name: string, version: string, ofStaged: bool): void {
            fakeModel.note(["named", name, version, ofStaged]);
        }

        function start_here(path: string): void {
            fakeModel.note(["start", path]);
        }

        function show_way(way: string): void {
            fakeModel.way = way;
        }

        function toggle(row: int): void {
            fakeModel.note(["toggle", row]);
        }

        function first_of(path: string): int {
            return 0;
        }

        function uses(path: string): var {
            return fakeModel.recorded.like("uses", {
                option: path.includes("system-path") ? "environment.systemPackages" : "",
                listed: path.includes("app"),
                has_log: path.includes("app")
            });
        }

        function search(query: string): var {
            const found = query === "app" ? [
                {
                    path: "/nix/store/aaaa-app-1.0",
                    name: "app",
                    version: "1.0",
                    output: "",
                    freed: 2048,
                    system: false
                }
            ] : [];
            return fakeModel.recorded.like("search", {
                matches: found.length,
                rows: found
            });
        }

        function lead_to(path: string): int {
            fakeModel.target = "app 1.0";
            return 1;
        }

        function show_all(): void {
            fakeModel.target = "";
        }

        function find_evidence(row: int): void {
            fakeModel.setProperty(row, "evidence", "asking");
        }

        function cancel_evidence(): void {
            fakeModel.note(["cancel"]);
        }
    }

    FakeApp {
        id: fakeApp

        dependenciesModel: fakeModel
        sectionPages: ({
                installed: {
                    searchFor: name => fakeApp.show(["search", name])
                }
            })

        installedModel: FakeModel {
            property string error: ""
            property int loads: 0

            function load(): void {
                loads++;
            }

            of: "InstalledModel"
            helpers: ["loads"]
        }
        changeModel: FakeModel {
            readonly property int revision: 0

            function package_state(attr: string): string {
                return "";
            }

            function package_states(attr: string): var {
                return like("package_states", []);
            }

            function setting(name: string, specialisation: string): var {
                return like("setting", {
                    state: ""
                });
            }

            function customised(attr: string): string {
                return "";
            }

            function specialisations(): var {
                return like("specialisations", []);
            }

            function source_list(): var {
                return like("source_list", []);
            }

            of: "ChangeModel"
        }
        packageModel: FakeModel {
            readonly property int revision: 0
            readonly property int size: 1
            readonly property var users: []

            function details(attr: string): var {
                return like("details", {
                    state: "ready",
                    installed: true,
                    installedIn: [""],
                    known: attr === "app",
                    meta: {
                        version: "2.51",
                        licenses: ["GPL-2.0-only"],
                        description: "Distributed version control",
                        longDescription: "Tracks files.",
                        mainProgram: "git",
                        homepage: "https://git-scm.com",
                        maintainers: ["alice"]
                    }
                });
            }

            function request_details(attr: string): void {
            }

            function problems(attr: string): var {
                return like("problems", []);
            }

            of: "PackageModel"
        }
        optionModel: FakeModel {
            readonly property int revision: 0

            function module_for(attr: string, prefix: string): string {
                return "";
            }

            of: "OptionModel"
        }
        pinsModel: FakePins {
        }
        systemModel: FakeModel {
            property bool running: false
            property string kind: "nixos"
            property var capabilities: like("capabilities", {
                native: true,
                specialisations: true,
                whole_system: true
            })

            of: "SystemModel"
        }
    }

    Component {
        id: pageComponent

        PackageDetailsPage {
            app: fakeApp
            attr: "pythonPackages.git"
            width: root.width
            height: root.height
        }
    }

    TestCase {
        id: testCase

        property var page: null

        function init(): void {
            fakeModel.clear();
            fakeModel.append([root.row("git", 0, {
                    open: true
                }), root.row("app", 1, {}), root.row("system-path", 1, {})]);
            fakeModel.calls = [];
            fakeModel.status = "ready";
            fakeApp.shown = [];
            fakeApp.installedModel.error = "";
            fakeApp.installedModel.loads = 0;
            testCase.page = createTemporaryObject(pageComponent, root);
            verify(testCase.page !== null);
        }

        function list(): var {
            return findChild(testCase.page, "packageDetails");
        }

        function pick(name: string): void {
            findChild(testCase.page, "packageTabs").picked(name);
        }

        function openTree(): void {
            pick("why");
            tryCompare(fakeModel, "calls", ["named git  false"]);
            tryVerify(() => list().itemAtIndex(2) !== null);
        }

        function test_each_tab_shows_its_own_part(): void {
            const facts = () => findChild(testCase.page, "definedIn").parent;
            verify(facts().visible);
            compare(list().count, 0);
            openTree();
            verify(!facts().visible);
            verify(findChild(testCase.page, "dependencySearch").visible);
            compare(list().count, 3);
            compare(fakeApp.installedModel.loads, 1);
            pick("about");
            verify(facts().visible);
            compare(list().count, 0);
            pick("why");
            wait(0);
            compare(fakeModel.calls.length, 1);
        }

        function test_the_tabs_stay_where_they_are(): void {
            testCase.page.height = 400;
            openTree();
            const tabs = findChild(testCase.page, "packageTabs");
            const place = () => Math.round(tabs.mapToItem(testCase.page, 0, 0).y);
            waitForRendering(testCase.page);
            list().contentY += 60;
            const before = place();
            pick("about");
            waitForRendering(testCase.page);
            verify(place() >= before);
            verify(place() < 400);
        }

        function test_customise_does_not_move_the_tabs(): void {
            const tabs = findChild(testCase.page, "packageTabs");
            const place = () => Math.round(tabs.mapToItem(testCase.page, 0, 0).y);
            waitForRendering(testCase.page);
            const before = place();
            pick("customise");
            waitForRendering(testCase.page);
            compare(place(), before);
        }

        function test_a_row_of_the_tree_works_as_on_its_page(): void {
            openTree();
            list().itemAtIndex(1).clicked();
            compare(list().currentIndex, 1);
            verify(fakeModel.calls.includes("toggle 1"));
            tryVerify(() => findChild(list().itemAtIndex(1), "dependencyDetails") !== null);
            findChild(list().itemAtIndex(1), "dependencyDetails").clicked();
            compare(fakeApp.shownOf("package"), ["app"]);
        }

        function test_a_match_leads_to_its_row(): void {
            openTree();
            const field = findChild(testCase.page, "dependencySearch");
            field.text = "app";
            field.accepted();
            tryCompare(list(), "count", 1);
            compare(findChild(testCase.page, "dependencyMatchCount").text, "1 match");
            tryVerify(() => list().itemAtIndex(0) !== null);
            list().itemAtIndex(0).clicked();
            compare(field.text, "");
            compare(list().count, 3);
            compare(list().currentIndex, 1);
        }

        function test_a_package_outside_of_the_system_is_searched_for(): void {
            fakeModel.clear();
            fakeModel.status = "missing";
            fakeModel.wanted = "git";
            pick("why");
            tryVerify(() => findChild(testCase.page, "dependencyPlaceholder")?.visible === true);
            const placeholder = findChild(testCase.page, "dependencyPlaceholder");
            compare(placeholder.text, "Not found under this name");
            placeholder.helpfulAction.trigger();
            compare(fakeApp.shown, [["section", "installed"], ["search", "git"]]);
        }

        function test_another_package_starts_another_tree(): void {
            openTree();
            testCase.page.attr = "hello";
            tryCompare(fakeModel, "calls", ["named git  false", "named hello  false"]);
        }

        function test_the_homepage_is_next_to_the_actions(): void {
            findChild(testCase.page, "packageHomepage").clicked();
            compare(fakeApp.shownOf("url"), ["https://git-scm.com"]);
            verify(findChild(testCase.page, "tryPackage").visible);
            verify(!findChild(testCase.page, "addPackage").here.enabled);
            verify(findChild(testCase.page, "addPackage").otherChannel.enabled);
        }

        name: "PackageTabs"
        when: windowShown
    }
}
