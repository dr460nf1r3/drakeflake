import QtQuick
import QtTest

import "../src/qml/pages/installed"

Item {
    id: root

    property string logPath: ""
    property string option: ""
    property string section: ""
    property var asked: null

    width: 800
    height: 600

    QtObject {
        id: fakeInstalled

        property var builds: null
        property string answer: ""

        function load_builds(): void {
        }

        function show_build_log(path: string): string {
            root.logPath = path;
            return fakeInstalled.answer;
        }
    }

    QtObject {
        id: fakeApp

        readonly property var installedModel: fakeInstalled
        readonly property var systemModel: ({
                running: false,
                capabilities: {
                    whole_system: true
                }
            })
        readonly property QtObject inputsModel: QtObject {
            readonly property FakeCaches caches: FakeCaches {
            }

            function who_has(paths: var): void {
                root.asked = paths;
            }
        }
        readonly property var pageStack: null

        function showSection(name: string): void {
            root.section = name;
        }

        function showOption(name: string): void {
            root.option = name;
        }
    }

    Component {
        id: pageComponent

        BuildTimesPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        function build(properties: var): var {
            return Object.assign({
                path: "/nix/store/a-boost-1.89.0",
                name: "boost",
                version: "1.89.0",
                seconds: 5400,
                has_log: true,
                cause: "overlay",
                reason: {
                    origin: "system-packages",
                    unit: "",
                    option: "environment.systemPackages",
                    chain: ["nixos-system-alpha", "system-path", "boost-1.89.0"]
                }
            }, properties);
        }

        function show(rows: var): var {
            fakeInstalled.builds = {
                rows: rows,
                seconds: 5460,
                short: 700,
                short_seconds: 60,
                untimed: 0
            };
            return createTemporaryObject(pageComponent, root);
        }

        function row(page: var, index: int): var {
            const list = findChild(page, "buildTimesList");
            tryVerify(() => list.itemAtIndex(index) !== null);
            return list.itemAtIndex(index);
        }

        function init(): void {
            root.logPath = "";
            root.section = "";
            fakeInstalled.answer = "";
        }

        function test_the_summary_is_in_view_when_the_answer_arrives(): void {
            fakeInstalled.builds = null;
            const page = createTemporaryObject(pageComponent, root);
            const list = findChild(page, "buildTimesList");
            waitForRendering(page);

            fakeInstalled.builds = {
                rows: [build({}), build({}), build({}), build({}), build({}), build({}), build({}), build({})],
                seconds: 5460,
                short: 700,
                short_seconds: 60,
                untimed: 0
            };
            tryCompare(list, "count", 8);
            tryVerify(() => list.headerItem.height > 0 && list.contentY === list.originY);
        }

        function test_aRowNamesItsTimeAndOpensTheOptionAndTheLog(): void {
            const page = show([build({})]);
            const boost = row(page, 0);

            verify(findChild(page, "buildTimesSummary").text.includes("1 h 31 min"));
            verify(findChild(page, "buildTimesRest").text.includes("700"));
            compare(findChild(boost, "buildTime").text, "1 h 30 min");
            compare(findChild(boost, "buildChain").text, "system-path › boost-1.89.0");
            verify(findChild(boost, "buildCause").text.includes("overlay"));

            findChild(boost, "buildOption").clicked();
            compare(root.option, "environment.systemPackages");

            findChild(boost, "buildLog").clicked();
            compare(root.logPath, "/nix/store/a-boost-1.89.0");
            compare(root.section, "log");
        }

        function test_theCachesAreAskedForEveryBuild(): void {
            const page = show([build({})]);
            findChild(page, "whoHasIt").clicked();
            compare(root.asked, ["/nix/store/a-boost-1.89.0"]);
            page.actions.find(action => action.objectName === "buildTimesCaches").trigger();
            compare(root.section, "caches");
        }

        function test_oneOtherBuildIsNamedInTheSingular(): void {
            const page = show([build({})]);
            fakeInstalled.builds = Object.assign({}, fakeInstalled.builds, {
                short: 1,
                short_seconds: 4,
                untimed: 1
            });
            const rest = findChild(page, "buildTimesRest").text;
            verify(rest.includes("1 more build took"), rest);
            verify(rest.includes("1 more build, such as a unit, has"), rest);
        }

        function test_whatIsUnknownIsNotClaimed(): void {
            const page = show([build({
                    seconds: null,
                    has_log: false,
                    cause: "",
                    reason: null
                })]);
            const boost = row(page, 0);

            compare(findChild(boost, "buildTime").text, "time unknown");

            for (const hidden of ["buildCause", "buildReason", "buildChain", "buildOption", "buildLog"])
                verify(!findChild(boost, hidden).visible, hidden);
        }

        function test_aRefusedLogStaysOnThePage(): void {
            fakeInstalled.answer = "busy <now>";
            const page = show([build({})]);
            findChild(row(page, 0), "buildLog").clicked();

            verify(findChild(page, "buildTimesError").visible);
            verify(findChild(page, "buildTimesError").text.includes("&lt;now&gt;"));
            compare(root.section, "");
        }

        function test_theLogsAreReadBeforeNothingIsSaid(): void {
            const page = show([]);
            const placeholder = findChild(page, "buildTimesPlaceholder");

            verify(placeholder.visible && !placeholder.busy);
            verify(!findChild(page, "buildTimesSummary").visible);
            fakeInstalled.builds = null;
            verify(placeholder.visible && placeholder.busy);
        }

        name: "BuildTimesPage"
        when: windowShown
    }
}
