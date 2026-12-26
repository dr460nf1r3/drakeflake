import QtQuick
import QtTest

import "../src/qml/pages"
import "../src/qml/pages/installed/origins.js" as Origins
import "../src/qml/pages/packages/lists.js" as Lists

Item {
    id: root

    width: 800
    height: 600

    FakeModel {
        id: fakeModel

        property bool loading: false
        property string error: ""
        property int count: 2
        property var total_size: 5368709120
        property int loads: 0
        property var by_hand: []
        property string removed: ""
        readonly property var rows: [row("firefox", "146.0", 1073741824), row("glibc", "2.42", 52428800), row("nixos-system-alpha", "26.05", 5368709120)]

        function row(name: string, version: string, freed: var): var {
            return {
                path: "/nix/store/aaaa-" + name + "-" + version,
                name: name,
                version: version,
                output: "",
                size: 52428800,
                freed: freed,
                system: name.startsWith("nixos-system-"),
                users: 1,
                several: false
            };
        }

        function load(): void {
            fakeModel.loads++;
        }

        function load_by_hand(): void {
        }

        function remove_by_hand(element: string): string {
            fakeModel.removed = element;
            return "";
        }

        function search(query: string, order: string, several: bool): var {
            const rows = several ? [] : fakeModel.rows.filter(entry => entry.name.includes(query));
            return fakeModel.like("search", {
                matches: rows.length,
                rows: rows
            });
        }

        function reasons(path: string): var {
            return fakeModel.like("reasons", {
                more: 3,
                chains: [
                    {
                        origin: "system-packages",
                        unit: "",
                        option: "environment.systemPackages",
                        chain: ["nixos-system-alpha", "system-path", "firefox-146.0"]
                    }
                ]
            });
        }

        of: "InstalledModel"
        helpers: ["loads", "removed", "rows", "row"]
    }

    FakeApp {
        id: fakeApp

        installedModel: fakeModel

        packageModel: FakeModel {
            readonly property int revision: 0
            readonly property int size: 1

            function details(name: string): var {
                return like("details", {
                    installed: true,
                    known: name === "firefox"
                });
            }

            of: "PackageModel"
        }
    }

    Component {
        id: pageComponent

        InstalledPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        property var page: null

        function init(): void {
            fakeModel.error = "";
            fakeModel.count = 2;
            page = createTemporaryObject(pageComponent, root);
            verify(page !== null);
        }

        function list(): var {
            return findChild(page, "installedList");
        }

        function test_aClickShowsAndHidesTheReasons(): void {
            tryCompare(list(), "count", 3);
            tryVerify(() => list().itemAtIndex(0) !== null);
            const row = list().itemAtIndex(0);
            verify(findChild(row, "chainText") === null);
            mouseClick(row, 40, 10);
            tryVerify(() => findChild(row, "chainText") !== null);
            compare(findChild(row, "chainText").text, "system-path › firefox-146.0");
            verify(findChild(row, "moreReasons").visible);
            verify(findChild(row, "showDependencies").visible);
            waitForRendering(row);
            mouseClick(findChild(row, "originOption"));
            compare(fakeApp.shownOf("option"), ["environment.systemPackages"]);
            mouseClick(row, 40, 10);
            tryVerify(() => findChild(row, "chainText") === null);
        }

        function test_theSizesStandBelowEachOther(): void {
            tryCompare(list(), "count", 3);
            tryVerify(() => list().itemAtIndex(2) !== null);
            const rows = [0, 1, 2].map(index => list().itemAtIndex(index));
            waitForRendering(rows[0]);
            compare(rows.map(row => findChild(row, "itselfSize").visible), [true, true, true]);

            for (const name of ["itselfSize", "freedSize"]) {
                const edges = rows.map(row => {
                    const label = findChild(row, name);
                    return label.mapToItem(row, label.width, 0).x;
                });
                compare(new Set(edges).size, 1, name + " ends at " + edges.join());
            }
        }

        function test_theSystemItselfFreesNothing(): void {
            tryVerify(() => list().itemAtIndex(2) !== null);
            const system = list().itemAtIndex(2);
            verify(system.modelData.system);
            verify(findChild(system, "systemTag").visible);
            compare(findChild(system, "freedSize").text, "");
            verify(!findChild(list().itemAtIndex(0), "systemTag").visible);
            verify(findChild(list().itemAtIndex(0), "freedSize").text.startsWith("frees "));
        }

        function test_refreshReadsAgain(): void {
            const before = fakeModel.loads;
            page.actions.find(action => action.objectName === "refreshInstalled").trigger();
            compare(fakeModel.loads, before + 1);
        }

        function test_aPackageOfAListCanBeRemoved(): void {
            for (const [name, offered] of [["firefox", true], ["glibc", false]]) {
                page.searchFor(name);
                tryVerify(() => list().itemAtIndex(0) !== null && list().itemAtIndex(0).modelData.name === name);
                page.openPath = list().itemAtIndex(0).modelData.path;
                tryVerify(() => findChild(list().itemAtIndex(0), "removeFromMyFile") !== null);
                compare(findChild(list().itemAtIndex(0), "removeFromMyFile").visible, offered);
            }

            const packages = fakeApp.packageModel;
            verify(!Lists.isListed(packages, "firefox", {
                chains: [
                    {
                        origin: "system-packages",
                        chain: ["nixos-system-alpha", "system-path", "chromium-1", "firefox-146.0"]
                    }
                ]
            }));
        }

        function test_searchForWritesTheField(): void {
            page.searchFor("glibc");
            compare(findChild(page, "installedSearch").text, "glibc");
            compare(list().count, 1);
            page.several = true;
            compare(list().count, 0);
            verify(findChild(page, "installedPlaceholder").visible);
        }

        function test_anErrorIsShown(): void {
            fakeModel.error = "no <b>system</b>";
            fakeModel.count = 0;
            page.searchFor("nothing");
            const placeholder = findChild(page, "installedPlaceholder");
            verify(placeholder.visible);
            verify(placeholder.explanation.includes("&lt;b&gt;"));
        }

        function test_everyOriginHasItsOwnText(): void {
            const texts = ["system-packages", "home-packages", "user-packages", "firmware", "unit", "profile", "system"].map(origin => Origins.text({
                    origin: origin,
                    unit: "sshd.service"
                }));
            compare(new Set(texts).size, texts.length);
            verify(texts[4].includes("sshd.service"));
        }

        function test_theKeyboardWalksAndOpensTheRows(): void {
            tryCompare(list(), "count", 3);
            list().forceActiveFocus(Qt.TabFocusReason);
            keyClick(Qt.Key_Down);
            compare(list().currentIndex, 0);
            keyClick(Qt.Key_Down);
            const row = list().itemAtIndex(1);
            verify(findChild(row.background, "focusFrame").visible);
            keyClick(Qt.Key_Return);
            tryVerify(() => findChild(row, "chainText") !== null);
        }

        function test_enterOnAButtonKeepsTheRowOpen(): void {
            tryCompare(list(), "count", 3);
            list().forceActiveFocus();
            list().currentIndex = 0;
            keyClick(Qt.Key_Return);
            const row = list().itemAtIndex(0);
            tryVerify(() => findChild(row, "originOption") !== null);
            const button = findChild(row, "originOption");
            button.forceActiveFocus();
            keyClick(Qt.Key_Return);
            verify(page.openPath !== "");
        }

        function test_newRowsAreNotMarkedByThemselves(): void {
            tryCompare(list(), "count", 3);
            list().forceActiveFocus();
            page.searchFor("glibc");
            tryCompare(list(), "count", 1);
            compare(list().currentIndex, -1);
            verify(!findChild(list().itemAtIndex(0).background, "focusFrame").visible);
        }

        name: "InstalledPage"
        when: windowShown
    }
}
