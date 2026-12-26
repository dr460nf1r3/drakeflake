import QtQuick
import QtQuick.Layouts
import QtTest

import "../src/qml/pages/packages"

Item {
    id: root

    property int loads: 0
    property int downloads: 0
    property int searches: 0
    property var picked: []

    width: 900
    height: 600

    FakeModel {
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
            return fakeCatalog.like("search", all.filter(app => app.attr.includes(query) && (category === "" || app.attr === "app7")));
        }

        of: "CatalogModel"
    }

    FakeModel {
        id: fakePackages

        property int size: 10
        property string error: ""
        readonly property int revision: 0

        function problems(attr: string): var {
            return fakePackages.like("problems", []);
        }

        function details(attr: string): var {
            return fakePackages.like("details", {
                installed: attr === "app1"
            });
        }

        of: "PackageModel"
    }

    FakeModel {
        id: fakeChanges

        property int revision: 0
        property string added: ""

        function package_state(attr: string): string {
            return attr === fakeChanges.added ? "add" : "";
        }

        function package_states(attr: string): var {
            return fakeChanges.like("package_states", []);
        }

        function customised(attr: string): string {
            return "";
        }

        of: "ChangeModel"
        helpers: ["added"]
    }

    Component {
        id: pageComponent

        ColumnLayout {
            width: root.width
            height: root.height

            AppSearchBar {
                Layout.fillWidth: true
                apps: view
            }

            AppsView {
                id: view

                Layout.fillWidth: true
                Layout.fillHeight: true
                catalog: fakeCatalog
                packages: fakePackages
                changes: fakeChanges

                onAppPicked: (attr, id) => root.picked = [attr, id]
            }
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
            root.picked = [];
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
            verify(placeholder.explanation.includes("GitHub") && placeholder.explanation.includes("19 MB"));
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
            tryCompare(root, "loads", before + 1);
        }

        function test_searchAndCategoryNarrowTheList(): void {
            const page = pageWith({});
            const list = findChild(page, "appList");
            compare(list.count, 40);
            compare(findChild(page, "appCount").text, "40 apps");

            findChild(page, "appSearch").queryCommitted("app1");
            compare(list.count, 11);
            findChild(page, "appSearch").queryCommitted("");
            findChild(page, "appCategory").picked("games");
            compare(list.count, 1);
        }

        function test_theKeyboardReachesAndOpensAnApp(): void {
            const page = pageWith({});
            const list = findChild(page, "appList");
            compare(list.currentIndex, -1);

            list.forceActiveFocus(Qt.TabFocusReason);
            compare(list.currentIndex, 0);
            keyClick(Qt.Key_Down);
            keyClick(Qt.Key_Return);
            compare(root.picked, ["app1", "id1"]);
        }

        function test_aRowTellsItsStateAndShowsForeignTextPlain(): void {
            const page = pageWith({});
            const list = findChild(page, "appList");
            const row = list.itemAtIndex(1);
            compare(findChild(row, "appName").textFormat, Text.PlainText);
            compare(row.Accessible.name, "App <b>1");
            verify(findChild(row, "appFallback").visible);
            verify(findChild(row, "appTags").installed);

            const other = findChild(list.itemAtIndex(2), "appTags");
            verify(!other.visible);
            fakeChanges.added = "app2";
            fakeChanges.revision++;
            verify(other.visible);
        }

        function test_aMessageKeepsThePlaceInTheList(): void {
            const page = pageWith({});
            const list = findChild(page, "appList");
            list.currentIndex = 30;
            const before = root.searches;

            // One signal tells about all properties of the real model.
            fakeCatalog.stateChanged();
            compare(root.searches, before);
            compare(list.currentIndex, 30);

            fakeCatalog.revision++;
            compare(root.searches, before + 1);
        }

        function test_onlyAnOldListSaysThatNewerAppsAreMissing(): void {
            const page = pageWith({});
            const hint = findChild(page, "appListHint");
            const day = 86400000;
            fakeCatalog.built = "2026-02-19T09:15:59Z";
            compare(findChild(page, "appListDate").text, "List of 19 Feb 2026");
            fakeCatalog.built = new Date(Date.now() - 13 * day).toISOString();
            compare(hint.text, "");
            fakeCatalog.built = new Date(Date.now() - 15 * day).toISOString();
            compare(hint.text, "Newer apps are missing.");
        }

        function test_aNewerListIsOnlyOffered(): void {
            const page = pageWith({
                newer: true
            });
            const refresh = findChild(page, "appsRefresh");
            verify(findChild(page, "appListHint").text.includes("19 MB"));
            compare(root.downloads, 0);
            refresh.clicked();
            compare(root.downloads, 1);

            fakeCatalog.downloading = true;
            verify(!refresh.enabled);
        }

        name: "AppsPage"
        when: windowShown
    }
}
