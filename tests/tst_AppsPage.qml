import QtQuick
import QtTest

import "../src/qml/pages/packages"

Item {
    id: root

    property var shown: []
    property int loads: 0
    property int downloads: 0
    property int searches: 0

    width: 900
    height: 600

    QtObject {
        id: fakeCatalog

        property string state: "ready"
        property int count: 40
        property int revision: 0
        property string built: "2026-02-19T09:15:59Z"
        property bool downloading: false
        property bool newer: false
        property string error: ""

        function load(languages: var): void {
            root.loads++;
        }

        function download(): void {
            root.downloads++;
        }

        function dismiss_error(): void {
            fakeCatalog.error = "";
        }

        function search(query: string, category: string): var {
            root.searches++;
            const all = Array.from({
                length: 40
            }, (_, number) => ({
                        id: "id" + number,
                        attr: "app" + number,
                        name: "App <b>" + number,
                        summary: "Summary",
                        icon: ""
                    }));
            return all.filter(app => app.attr.includes(query) && (category === "" || app.attr === "app7"));
        }
    }

    QtObject {
        id: fakePackages

        property int size: 10
        property string error: ""
        readonly property int revision: 0

        function problems(attr: string): var {
            return [];
        }

        function details(attr: string): var {
            return {
                installed: attr === "app1"
            };
        }
    }

    QtObject {
        id: fakeChanges

        property int revision: 0
        property string added: ""

        function package_state(attr: string): string {
            return attr === fakeChanges.added ? "add" : "";
        }

        function package_states(attr: string): var {
            return [];
        }

        function customised(attr: string): string {
            return "";
        }
    }

    QtObject {
        id: fakeApp

        readonly property var catalogModel: fakeCatalog
        readonly property var packageModel: fakePackages
        readonly property var changeModel: fakeChanges
        readonly property bool vibrancy: false
        readonly property var pageStack: null

        function showApp(attr: string, id: string): void {
            root.shown = [attr, id];
        }
    }

    Component {
        id: pageComponent

        AppsPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        function pageWith(state: var): var {
            Object.assign(fakeCatalog, {
                state: "ready",
                count: 40,
                downloading: false,
                newer: false,
                error: ""
            }, state);
            const page = createTemporaryObject(pageComponent, root);
            verify(waitForRendering(page));
            return page;
        }

        function init(): void {
            root.shown = [];
            root.loads = 0;
            root.downloads = 0;
            fakePackages.error = "";
            fakeChanges.added = "";
        }

        function test_nothingIsDownloadedBeforeTheButton(): void {
            const page = pageWith({
                state: "absent",
                count: 0
            });
            const placeholder = findChild(page, "appsPlaceholder");
            verify(placeholder.visible);
            verify(!findChild(page, "appSearch").visible);
            verify(placeholder.explanation.includes("GitHub") && placeholder.explanation.includes("12 MB"));
            compare(root.downloads, 0);

            placeholder.helpfulAction.trigger();
            compare(root.downloads, 1);

            fakeCatalog.downloading = true;
            verify(placeholder.busy && !placeholder.helpfulAction.enabled);

            fakeCatalog.downloading = false;
            fakeCatalog.error = "no <net>";
            verify(placeholder.explanation.includes("&lt;net&gt;"));
            verify(placeholder.helpfulAction.enabled);
        }

        function test_aMissingIndexIsWaitedForOrExplained(): void {
            const page = pageWith({
                state: "waiting"
            });
            const placeholder = findChild(page, "appsPlaceholder");
            verify(placeholder.busy);

            fakePackages.error = "eval failed";
            verify(!placeholder.busy && !placeholder.helpfulAction.enabled);
            compare(placeholder.icon.name, "data-error");

            const before = root.loads;
            fakePackages.size++;
            compare(root.loads, before + 1);
        }

        function test_searchAndCategoryNarrowTheGrid(): void {
            const page = pageWith({});
            const grid = findChild(page, "appGrid");
            compare(grid.count, 40);
            verify(findChild(page, "appSummaryLine").text.includes("newer apps are missing"));

            findChild(page, "appSearch").queryCommitted("app1");
            compare(grid.count, 11);
            findChild(page, "appSearch").queryCommitted("");
            findChild(page, "appCategory").picked("games");
            compare(grid.count, 1);
        }

        function test_theKeyboardReachesAndOpensAnApp(): void {
            const page = pageWith({});
            const grid = findChild(page, "appGrid");
            compare(grid.currentIndex, -1);

            grid.forceActiveFocus(Qt.TabFocusReason);
            compare(grid.currentIndex, 0);
            keyClick(Qt.Key_Right);
            keyClick(Qt.Key_Return);
            compare(root.shown, ["app1", "id1"]);
        }

        function test_aTileTellsItsStateAndShowsForeignTextPlain(): void {
            const page = pageWith({});
            const grid = findChild(page, "appGrid");
            const tile = grid.itemAtIndex(1);
            compare(findChild(tile, "appName").textFormat, Text.PlainText);
            compare(tile.Accessible.name, "App <b>1");
            verify(findChild(tile, "appFallback").visible);
            verify(findChild(tile, "appTags").installed);

            const other = findChild(grid.itemAtIndex(2), "appTags");
            verify(!other.visible);
            fakeChanges.added = "app2";
            fakeChanges.revision++;
            verify(other.visible);
        }

        function test_aMessageKeepsThePlaceInTheGrid(): void {
            const page = pageWith({});
            const grid = findChild(page, "appGrid");
            grid.currentIndex = 30;
            const before = root.searches;

            // One signal tells about all properties of the real model.
            fakeCatalog.stateChanged();
            compare(root.searches, before);
            compare(grid.currentIndex, 30);

            fakeCatalog.revision++;
            compare(root.searches, before + 1);
        }

        function test_aNewerListIsOnlyOffered(): void {
            const page = pageWith({
                newer: true
            });
            const message = findChild(page, "appsNewer");
            verify(message.visible);
            compare(root.downloads, 0);
            message.actions[0].trigger();
            compare(root.downloads, 1);
        }

        name: "AppsPage"
        when: windowShown
    }
}
