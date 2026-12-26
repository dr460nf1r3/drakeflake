import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/main"

Item {
    id: root

    property int triggered: 0

    width: 300
    height: 300

    Controls.MenuBar {
        id: menuBar

        Controls.Menu {
            title: "View"

            Controls.Action {
                text: "Overview"
            }

            Controls.MenuSeparator {
            }

            Controls.Menu {
                title: "Maintain"

                Controls.Action {
                    text: "Cleanup"

                    onTriggered: root.triggered++
                }
            }
        }
    }

    Component {
        id: mirrorComponent

        GlobalMenu {
            source: menuBar
        }
    }

    TestCase {
        function test_aSubmenuIsMirroredWithItsEntries(): void {
            const mirror = mirrorComponent.createObject(null);
            tryCompare(mirror.menus, "length", 1);
            const items = mirror.menus[0].items;
            compare(Array.from(items).map(item => item.separator), [false, true, false]);
            compare(items[0].text, "Overview");
            compare(items[2].subMenu.title, "Maintain");
            items[2].subMenu.items[0].triggered();
            compare(root.triggered, 1);
            mirror.destroy();
        }

        name: "GlobalMenu"
        when: windowShown
    }
}
