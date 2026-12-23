pragma ComponentBehavior: Bound

import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/main"

Item {
    id: root

    width: 100
    height: 100

    Component {
        id: windowComponent

        Kirigami.ApplicationWindow {
            id: window

            property string section: "overview"
            property int clicks: 0

            width: 1200
            height: 600
            visible: true

            globalDrawer: NavigationDrawer {
                section: window.section
                windowWidth: 1200
                generations: true
                hive: true
                fleetCount: 0
                pullsCount: 0
                changeCount: 0
                running: false
                macos: false
                toolBarHeight: 40
                vibrancy: false

                onSectionChosen: name => {
                    window.clicks += 1;
                    window.section = name;
                }
            }
        }
    }

    TestCase {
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
            return drawer.rowOf(drawer.scroller.contentItem, drawer.leaf(section));
        }

        function test_aClickedEntryDoesNotMoveTheList_data(): var {
            return [
                {
                    tag: "scrolled to the end",
                    height: 600,
                    back: 0
                },
                {
                    tag: "in the middle",
                    height: 600,
                    back: 30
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
                mouseClick(entry(window, section));
                compare(window.section, section);
                wait(50);
                compare(list.contentY, end, section);
            }
        }

        function test_anEntryChosenElsewhereComesIntoView(): void {
            const window = opened(600);
            const list = window.globalDrawer.scroller;
            compare(list.contentY, 0);
            window.section = "about";
            const about = entry(window, "about");
            tryVerify(() => about.mapToItem(list, 0, 0).y + about.height <= list.height + 1);
            window.section = "overview";
            tryVerify(() => entry(window, "overview").mapToItem(list, 0, 0).y >= 0);
        }

        function test_theCurrentEntryStaysMarkedWhenClickedAgain(): void {
            const window = opened(600);
            mouseClick(entry(window, "overview"));
            compare(window.clicks, 1);
            verify(entry(window, "overview").children.some(child => child.checked === true));
        }

        name: "NavigationDrawer"
        when: windowShown
    }
}
