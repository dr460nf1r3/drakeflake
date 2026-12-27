pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/main"
import "../src/qml/main/drawer.js" as Drawer

Item {
    id: root

    width: 100
    height: 100

    FakeModel {
        id: fakeSystem

        property var capabilities: ({})
        property string flake: "/etc/nixos"
        property string host: "alpha"

        of: "SystemModel"
    }

    FakeTargets {
        id: fakeTargets
    }

    Component {
        id: windowComponent

        Kirigami.ApplicationWindow {
            id: window

            property string section: "overview"
            property int clicks: 0
            property string target: ""
            property bool narrow: false

            width: 1200
            height: 600
            visible: true

            globalDrawer: NavigationDrawer {
                section: window.section
                windowWidth: window.narrow ? 300 : 1200
                generations: true
                hive: true
                fleetCount: 0
                pullsCount: 0
                changeCount: 0
                running: false
                macos: false
                toolBarHeight: 40
                vibrancy: false
                targets: fakeTargets
                system: fakeSystem

                onTargetChosen: name => window.target = name
                onSectionChosen: name => {
                    window.clicks += 1;
                    window.section = name;
                }
            }
        }
    }

    TestCase {
        function init(): void {
            fakeSystem.capabilities = {
                whole_system: true
            };
        }

        function opened(height: real): var {
            const window = createTemporaryObject(windowComponent, root, {
                height: height
            });
            verify(waitForRendering(window.contentItem));
            // Or the first click counts as the second of a double click.
            wait(Application.styleHints.mouseDoubleClickInterval);
            return window;
        }

        function entry(window: var, section: string): var {
            const drawer = window.globalDrawer;
            return Drawer.rowOf(drawer.scroller.contentItem, drawer.leaf(section));
        }

        function test_aClickedEntryDoesNotMoveTheList_data(): var {
            return [
                {
                    tag: "scrolled to the end",
                    height: 600,
                    back: 0
                },
                {
                    tag: "just before the end",
                    height: 600,
                    back: 10
                },
                {
                    tag: "everything fits",
                    height: 1400,
                    back: 0
                }
            ];
        }

        function test_aClickedEntryDoesNotMoveTheList(data: var): void {
            const window = opened(data.height);
            const list = window.globalDrawer.scroller;
            const end = Math.max(0, list.contentHeight - list.height - data.back);
            list.contentY = end;
            wait(50);

            for (const section of ["docs", "about", "docs"]) {
                mouseMove(entry(window, section));
                // Beside the arrow of the fade, which is in the middle.
                mouseClick(entry(window, section), 20);
                compare(window.section, section);
                compare(list.contentY, end, section + " before the next frame");
                wait(50);
                compare(list.contentY, end, section);
            }
        }

        function test_aHomeHidesWhatOnlyASystemHas(): void {
            const window = opened(600);
            const shown = name => window.globalDrawer.leaf(name).visible;
            verify(shown("home") && shown("impermanence"));
            fakeSystem.capabilities = {
                whole_system: false
            };
            verify(!shown("home") && !shown("impermanence"));
            verify(shown("generations") && shown("packages"));
        }

        function test_theTargetButtonFitsIntoTheHeader(): void {
            const header = opened(600).globalDrawer.header;
            const button = findChild(header, "targetButton");
            const row = header.contentItem[0];
            const top = button.mapToItem(row, 0, 0).y;
            verify(button.height > 0);
            verify(top >= 0 && top + button.height <= row.height, "from " + top + " to " + (top + button.height) + " of " + row.height);
        }

        function test_theFirstEntryIsAboveTheFade_data(): var {
            return [
                {
                    tag: "wide",
                    section: "secrets",
                    narrow: false
                },
                {
                    tag: "collapsed",
                    section: "history",
                    narrow: true
                }
            ];
        }

        function test_theFirstEntryIsAboveTheFade(data: var): void {
            const window = createTemporaryObject(windowComponent, root, {
                section: data.section,
                narrow: data.narrow
            });
            const list = window.globalDrawer.scroller;
            const bottom = () => {
                const row = entry(window, data.section);
                return row.mapToItem(list, 0, row.height).y;
            };
            tryVerify(() => list.height > 0 && bottom() <= list.height - window.globalDrawer.fade.height);
            wait(100);
            verify(bottom() <= list.height - window.globalDrawer.fade.height);
        }

        function test_anEntryChosenElsewhereComesIntoView(): void {
            const window = opened(600);
            const list = window.globalDrawer.scroller;
            compare(list.contentY, 0);
            window.section = "about";
            const about = entry(window, "about");
            tryVerify(() => about.mapToItem(list, 0, 0).y + about.height <= list.height + 1);
            window.section = "overview";
            tryCompare(list, "contentY", 0);
            const fade = findChild(list.parent, "moreBelow");
            const row = entry(window, "checkup");
            window.section = "checkup";
            tryVerify(() => row.mapToItem(list, 0, 0).y + row.height <= list.height - fade.height + 1, 1000, "the chosen entry is under the fade");
            window.section = "overview";
            tryVerify(() => entry(window, "overview").mapToItem(list, 0, 0).y >= 0);
        }

        function test_theCurrentEntryStaysInViewWhenTheListGetsLower(): void {
            const window = opened(900);
            const list = window.globalDrawer.scroller;
            const row = entry(window, "impermanence");
            window.section = "impermanence";
            const inView = () => {
                const top = row.mapToItem(list, 0, 0).y;
                return top >= 0 && top + row.height <= list.height + 1;
            };
            tryVerify(inView);
            wait(50);
            window.height = 600;
            tryVerify(inView);
        }

        function test_theFocusFollowsASectionChosenElsewhere(): void {
            const window = opened(900);
            entry(window, "packages").children[0].forceActiveFocus(Qt.TabFocusReason);
            verify(entry(window, "packages").children[0].activeFocus);
            window.section = "changes";
            tryVerify(() => entry(window, "changes").children[0].activeFocus);
        }

        function test_theFocusStaysWhenTheListGetsLower(): void {
            const window = opened(900);
            const packages = entry(window, "packages").children[0];
            packages.forceActiveFocus(Qt.TabFocusReason);
            window.height = 600;
            wait(50);
            verify(packages.activeFocus);
        }

        function test_theCurrentEntryStaysMarkedWhenClickedAgain(): void {
            const window = opened(600);
            mouseClick(entry(window, "overview"));
            compare(window.clicks, 1);
            verify(entry(window, "overview").children.some(child => child.checked === true));
        }

        function test_aCollapsedSidebarKeepsTheCountAndTheTargets(): void {
            const window = opened(600);
            const drawer = window.globalDrawer;
            drawer.changeCount = 3;
            const badge = findChild(entry(window, "changes"), "changeBadge");
            verify(!badge.visible);
            drawer.windowWidth = 400;
            tryVerify(() => badge.visible);
            wait(400);
            const logo = findChild(drawer.header, "drawerLogo");
            const button = findChild(drawer.header, "targetButton");
            mouseClick(logo);
            tryVerify(() => button.menu.opened);
            button.menu.close();
        }

        function test_aClickHidesTheTooltipUntilThePointerLeaves_data(): var {
            return [
                {
                    tag: "wide",
                    windowWidth: 1200
                },
                {
                    tag: "collapsed",
                    windowWidth: 400
                }
            ];
        }

        function test_aClickHidesTheTooltipUntilThePointerLeaves(data: var): void {
            const window = opened(600);
            window.globalDrawer.windowWidth = data.windowWidth;
            wait(400);
            const row = entry(window, "recipes").children[0];
            const tip = Array.from(row.data).find(child => child instanceof Controls.ToolTip);
            mouseMove(row, 5, 5);
            tryVerify(() => tip.visible, 3000);
            mouseClick(row, 5, 5);
            tryVerify(() => !tip.visible);
            mouseMove(row, 8, 8);
            wait(Kirigami.Units.toolTipDelay + 200);
            verify(!tip.visible, "the tooltip came back over the page");
            mouseMove(entry(window, "packages").children[0], 5, 5);
            mouseMove(row, 5, 5);
            tryVerify(() => tip.visible, 3000, "the tooltip never comes back");
        }

        function test_anEntryUnderTheFadeTakesTheClick(): void {
            const window = opened(600);
            const list = window.globalDrawer.scroller;
            const fade = findChild(list.parent, "moreBelow");
            const row = entry(window, "pulls");
            list.contentY = row.mapToItem(list.contentItem, 0, 0).y + row.height - list.height;
            const before = list.contentY;
            verify(before > 0 && fade.visible);
            verify(row.mapToItem(list, 0, row.height / 2).y > list.height - fade.height, "the entry is not under the fade");
            wait(50);
            mouseMove(row, 20);
            mouseClick(row, 20);
            compare(window.section, "pulls");
            wait(50);
            compare(list.contentY, before);
        }

        function test_aListThatGoesOnSaysSo(): void {
            const window = opened(600);
            const list = window.globalDrawer.scroller;
            const hint = findChild(list.parent, "moreBelow");
            verify(hint.visible);
            mouseClick(findChild(hint, "moreBelowArrow"));
            compare(window.section, "overview");
            verify(list.contentY > 0, "a click on the arrow does not scroll");
            list.contentY = list.contentHeight - list.height;
            verify(!hint.visible);
        }

        function test_aHeadingStartsAtTheIconsBelowIt(): void {
            const window = opened(600);
            const drawer = window.globalDrawer;
            const heading = Drawer.rowOf(drawer.scroller.contentItem, drawer.actions.find(action => action.expandible));
            const label = item => item.text === "Maintain" && item.visible ? item : Array.from(item.children).map(label).find(found => found) ?? null;
            const icon = Drawer.iconsIn(entry(window, "actions")).find(found => found.visible);
            const x = item => item.mapToItem(null, 0, 0).x;

            tryVerify(() => Math.abs(x(label(heading)) - x(icon)) <= 1, 2000, "the heading starts at " + x(label(heading)) + ", the icons at " + x(icon));
        }

        function test_theTargetIsChosenInTheHeader_data(): var {
            return [
                {
                    tag: "wide",
                    windowWidth: 1200
                },
                {
                    tag: "collapsed",
                    windowWidth: 400
                }
            ];
        }

        function test_theTargetIsChosenInTheHeader(data: var): void {
            const window = opened(600);
            const drawer = window.globalDrawer;
            drawer.windowWidth = data.windowWidth;
            const button = findChild(drawer.header, "targetButton");
            compare(drawer.collapsed, data.tag === "collapsed");
            tryVerify(() => drawer.collapsed || button.mapToItem(drawer.header, button.width, 0).x <= drawer.header.width);
            drawer.openTargets();
            tryVerify(() => button.menu.opened);
            keyClick(Qt.Key_Down);
            keyClick(Qt.Key_Down);
            keyClick(Qt.Key_Return);
            compare(window.target, "Servers");
        }

        name: "NavigationDrawer"
        when: windowShown
    }
}
