import QtQuick
import QtTest

import "../src/qml/pages/installed"
import "../src/qml/pages/installed/dependencies.js" as Dependencies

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
                    freed: 2048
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

        installedModel: FakeModel {
            property string error: ""
            property int loads: 0

            function load(): void {
                loads++;
            }

            function show_build_log(path: string): string {
                return "busy with " + path;
            }

            of: "InstalledModel"
            helpers: ["loads"]
        }
        packageModel: FakeModel {
            readonly property int revision: 0
            readonly property int size: 1

            function details(name: string): var {
                return like("details", {
                    installed: true,
                    known: name === "app"
                });
            }

            of: "PackageModel"
        }
        systemModel: FakeModel {
            property bool running: false

            of: "SystemModel"
        }
    }

    Component {
        id: pageComponent

        DependenciesPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        property var page: null

        function init(): void {
            fakeModel.clear();
            fakeModel.append([root.row("lib", 0, {
                    open: true
                }), root.row("app", 1, {}), root.row("system-path", 1, {
                    origin: "system-packages",
                    again: true
                }), Object.assign(root.row("", 1, {
                    next: 70
                }), {
                    path: "",
                    version: ""
                })]);
            fakeModel.calls = [];
            fakeModel.status = "ready";
            fakeModel.of_staged = false;
            fakeModel.way = "users";
            fakeModel.target = "";
            fakeApp.shown = [];
            fakeApp.installedModel.error = "";
            fakeApp.installedModel.loads = 0;
            page = createTemporaryObject(pageComponent, root);
            verify(page !== null);
            tryVerify(() => row(3) !== null);
        }

        function tree(): var {
            return findChild(page, "dependencyTree");
        }

        function row(index: int): var {
            return tree().itemAtIndex(index);
        }

        function button(index: int, name: string): var {
            tree().currentIndex = index;
            tryVerify(() => findChild(row(index), name) !== null);
            return findChild(row(index), name);
        }

        function test_a_click_opens_a_row_and_shows_its_actions(): void {
            verify(findChild(row(1), "dependencyCopy") === null);
            mouseClick(row(1), 100, 10);
            compare(fakeModel.calls, ["toggle 1"]);
            tryVerify(() => findChild(row(1), "dependencyCopy") !== null);
            verify(row(1).leftPadding > row(0).leftPadding);
        }

        function test_the_first_row_has_nothing_above_to_ask_about(): void {
            verify(!button(0, "dependencyWhichFile").visible);
            verify(!button(0, "dependencyStart").visible);
            verify(button(1, "dependencyWhichFile").visible);
        }

        function test_only_actions_that_fit_are_offered(): void {
            verify(button(1, "dependencyRemove").visible);
            verify(button(1, "dependencyDetails").visible);
            verify(!button(1, "dependencyOption").visible);
            button(1, "dependencyLog").clicked();
            compare(findChild(page, "dependencyError").problem, "busy with /nix/store/aaaa-app-1.0");
            verify(!button(2, "dependencyRemove").visible);
            verify(!button(2, "dependencyDetails").visible);
            verify(button(2, "dependencyFirst").visible);
            button(2, "dependencyOption").clicked();
            compare(fakeApp.shownOf("option"), ["environment.systemPackages"]);
        }

        function test_the_last_row_says_how_many_are_left(): void {
            compare(findChild(row(3), "dependencyRest").text, "Show more (70 left)");
            mouseClick(row(3), 100, 10);
            compare(fakeModel.calls, ["toggle 3"]);
            verify(findChild(row(3), "dependencyCopy") === null);
        }

        function test_the_file_is_shown_below_its_row(): void {
            button(1, "dependencyWhichFile").clicked();
            verify(!button(1, "dependencyWhichFile").enabled);
            findChild(row(1), "evidenceCancel").clicked();
            compare(fakeModel.calls, ["cancel"]);

            fakeModel.setProperty(1, "evidence_text", "bin/<b>app");
            fakeModel.setProperty(1, "evidence", "found");
            const text = findChild(row(1), "evidenceText");
            verify(text.visible);
            compare(findChild(text, "content").textFormat, TextEdit.PlainText);

            fakeModel.setProperty(1, "evidence", "failed");
            verify(!text.visible);
            verify(findChild(row(1), "evidenceError").text.includes("&lt;b&gt;"));
        }

        function test_the_switch_belongs_to_the_way_down(): void {
            const kept = findChild(page, "dependencyKept");
            verify(!kept.visible);
            findChild(page, "dependencyDirection").picked("needs");
            compare(fakeModel.way, "needs");
            verify(kept.visible);
            waitForRendering(page);
            mouseClick(kept);
            compare(fakeModel.way, "kept");
            verify(findChild(page, "dependencyNote").text.includes("add up"));
            mouseClick(kept);
            compare(fakeModel.way, "needs");
        }

        function test_a_match_leads_to_its_row(): void {
            const field = findChild(page, "dependencySearch");
            field.text = "app";
            field.accepted();
            const matches = findChild(page, "dependencyMatches");
            tryVerify(() => matches.itemAtIndex(0) !== null);
            matches.itemAtIndex(0).clicked();
            compare(field.text, "");
            compare(tree().currentIndex, 1);
            verify(findChild(page, "dependencyTarget").visible);
            findChild(page, "dependencyShowAll").clicked();
            compare(fakeModel.target, "");

            field.text = "nothing";
            field.accepted();
            verify(findChild(page, "dependencyNoMatch").visible);
        }

        function test_the_arrow_keys_open_and_close(): void {
            tree().forceActiveFocus();
            tree().currentIndex = 0;
            keyClick(Qt.Key_Right);
            compare(fakeModel.calls, []);
            keyClick(Qt.Key_Left);
            compare(fakeModel.calls, ["toggle 0"]);
            keyClick(Qt.Key_Down);
            compare(tree().currentIndex, 1);
            keyClick(Qt.Key_Right);
            keyClick(Qt.Key_Return);
            compare(fakeModel.calls, ["toggle 0", "toggle 1", "toggle 1"]);
        }

        function test_only_the_running_system_is_read(): void {
            compare(fakeApp.installedModel.loads, 1);
            fakeModel.of_staged = true;
            createTemporaryObject(pageComponent, root);
            compare(fakeApp.installedModel.loads, 1);
        }

        function test_an_empty_page_says_why_data(): var {
            return [
                {
                    tag: "waiting",
                    text: "Reading the running system…",
                    action: false
                },
                {
                    tag: "unchecked",
                    text: "The new system is not known",
                    action: false
                },
                {
                    tag: "missing",
                    text: "Not found under this name",
                    action: true
                }
            ];
        }

        function test_an_empty_page_says_why(data: var): void {
            const placeholder = findChild(page, "dependencyPlaceholder");
            verify(!placeholder.visible);
            fakeModel.clear();
            fakeModel.status = data.tag;
            verify(placeholder.visible);
            compare(placeholder.text, data.text);
            compare(placeholder.helpfulAction.enabled, data.action);
        }

        function test_an_error_ends_the_wait(): void {
            fakeModel.clear();
            fakeModel.status = "waiting";
            fakeApp.installedModel.error = "no <b>system</b>";
            const placeholder = findChild(page, "dependencyPlaceholder");
            verify(!placeholder.busy);
            compare(placeholder.text, "Cannot read the running system");
            verify(placeholder.explanation.includes("&lt;b&gt;"));
        }

        function test_a_changed_package_is_asked_by_its_new_version(): void {
            fakeApp.pageStack = {
                items: [page],
                depth: 1
            };
            Dependencies.showStaged(fakeApp, {
                name: "git",
                old: ["2.1"],
                new: ["2.1", "2.2"]
            });
            Dependencies.showInstalled(fakeApp, "git");
            compare(fakeModel.calls, ["named git 2.2 true", "named git  false"]);
            fakeApp.pageStack = null;
        }

        name: "DependenciesPage"
        when: windowShown
    }
}
