import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/pages/packages"

Item {
    id: root

    property int loads: 0
    property int downloads: 0
    property int searches: 0
    property var picked: []
    property string wanted: ""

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
                        summary: number === 3 ? "A summary that needs more than two lines. ".repeat(5) : "Summary",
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
                objectName: "testedApps"

                onAppPicked: (attr, id) => root.picked = [attr, id]
                onAllPackagesRequested: query => root.wanted = query
            }
        }
    }

    Component {
        id: backgroundComponent

        AppTileBackground {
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

        function test_aSearchWithoutAnAppGoesOnInAllPackages(): void {
            const page = pageWith({});
            const view = findChild(page, "testedApps");
            const placeholder = findChild(page, "appsPlaceholder");
            view.query = "nothing";
            verify(placeholder.visible);
            compare(placeholder.helpfulAction.text, "Search All Packages");
            placeholder.helpfulAction.trigger();
            compare(root.wanted, "nothing");
        }

        function test_searchAndCategoryNarrowTheList(): void {
            const page = pageWith({});
            const list = findChild(page, "appGrid");
            compare(list.count, 40);
            compare(findChild(page, "appCount").text, "40 apps");

            findChild(page, "appSearch").queryCommitted("app1");
            compare(list.count, 11);
            findChild(page, "appSearch").queryCommitted("");
            findChild(page, "appCategory").picked("games");
            compare(list.count, 1);
        }

        function test_theColumnsFillTheWidth_data(): var {
            return [[20, 1], [27, 1], [29, 2], [43, 3], [72, 5]].map(([units, columns]) => ({
                        tag: units + " grid units",
                        units: units,
                        columns: columns
                    }));
        }

        function test_theColumnsFillTheWidth(data: var): void {
            const page = pageWith({});
            const grid = findChild(page, "appGrid");
            page.width += data.units * Kirigami.Units.gridUnit - grid.width;
            tryCompare(grid, "width", data.units * Kirigami.Units.gridUnit);
            compare(grid.columns, data.columns);
            grid.forceLayout();
            compare(grid.itemAtIndex(data.columns).x, 0);
            verify(grid.width - grid.cellWidth * data.columns < data.columns, "an empty strip on the right");
        }

        function test_theCardsFitBesideAnOpenSidebar(): void {
            const page = pageWith({});
            page.width = 13 * Kirigami.Units.gridUnit;
            const grid = findChild(page, "appGrid");
            tryVerify(() => grid.mapToItem(page, 0, 0).x + grid.width <= page.width, 2000, "the grid is " + grid.width + " wide");
            const refresh = findChild(page, "appsRefresh");
            tryVerify(() => refresh.mapToItem(page, 0, 0).x + refresh.width <= page.width);
        }

        function test_theHeaderTakesOneRowWhenThereIsRoom(): void {
            const page = pageWith({});
            // The controls of macOS differ in height, so their middles are compared.
            const middle = name => {
                const item = findChild(page, name);
                return item.mapToItem(page, 0, item.height / 2).y;
            };
            fuzzyCompare(middle("appSearch"), middle("appCategory"), 1);
            page.width = 20 * Kirigami.Units.gridUnit;
            tryVerify(() => middle("appCategory") > middle("appSearch") + findChild(page, "appSearch").height / 2);
        }

        function test_theKeyboardReachesAndOpensAnApp(): void {
            const page = pageWith({});
            const grid = findChild(page, "appGrid");
            compare(grid.currentIndex, -1);

            grid.forceActiveFocus(Qt.TabFocusReason);
            compare(grid.currentIndex, 0);
            keyClick(Qt.Key_Right);
            compare(grid.currentIndex, 1);
            keyClick(Qt.Key_Down);
            compare(grid.currentIndex, 1 + grid.columns);
            keyClick(Qt.Key_Up);
            keyClick(Qt.Key_Left);
            compare(grid.currentIndex, 0);
            keyClick(Qt.Key_Right);
            keyClick(Qt.Key_Return);
            compare(root.picked, ["app1", "id1"]);

            keyClick(Qt.Key_Tab);
            verify(!grid.activeFocus, "a second stop for Tab in the grid");
        }

        function test_aNarrowerGridKeepsTheSelectedCardInView(): void {
            const page = pageWith({});
            const grid = findChild(page, "appGrid");
            grid.positionViewAtIndex(38, GridView.Contain);
            grid.itemAtIndex(38).clicked();
            page.width = 16 * Kirigami.Units.gridUnit;
            tryCompare(grid, "columns", 1);
            compare(grid.currentIndex, 38);
            tryVerify(() => {
                const card = grid.itemAtIndex(38);
                return card !== null && card.y >= grid.contentY && card.y + card.height <= grid.contentY + grid.height;
            });
        }

        function test_aNewSearchStartsAtTheTop(): void {
            const page = pageWith({});
            page.height = 300;
            const grid = findChild(page, "appGrid");
            grid.positionViewAtEnd();
            grid.currentIndex = 39;
            verify(grid.contentY > 0);
            findChild(page, "appSearch").queryCommitted("app1");
            verify(grid.contentHeight > grid.height);
            tryCompare(grid, "contentY", 0);
            compare(grid.currentIndex, -1);
        }

        function test_cardsAreEquallyHighAndHoldTheirTexts(): void {
            const page = pageWith({});
            fakeChanges.added = "app3";
            fakeChanges.revision++;
            const grid = findChild(page, "appGrid");
            const long = grid.itemAtIndex(3);
            const texts = findChild(long, "appTexts");
            verify(findChild(long, "appTags").visible);
            compare(findChild(long, "appSummary").lineCount, 2);
            verify(texts.implicitHeight <= long.availableHeight, texts.implicitHeight + " in " + long.availableHeight);
            compare(grid.itemAtIndex(0).height, long.height);
            verify(long.ToolTip.text.includes("App &lt;b&gt;3"));
            compare(grid.itemAtIndex(0).ToolTip.text, "");
        }

        function test_theStatesOfACardLookDifferent(): void {
            const looks = [[false, false, false], [false, true, false], [true, false, false], [true, false, true]].map(([selected, hovered, focused]) => {
                const card = createTemporaryObject(backgroundComponent, root, {
                    selected: selected,
                    hovered: hovered,
                    focused: focused
                });
                verify(card.color.a < 0.5, "the card hides a translucent window");
                return [card.color, card.border.color, findChild(card, "focusFrame").visible].join(" ");
            });
            compare(new Set(looks).size, looks.length);
        }

        function test_aCardTellsItsStateAndShowsForeignTextPlain(): void {
            const page = pageWith({});
            const list = findChild(page, "appGrid");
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
            const list = findChild(page, "appGrid");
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
            compare(findChild(page, "appListDate").text, "List of " + new Date(2026, 1, 19).toLocaleDateString(Qt.locale(), Locale.ShortFormat));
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
