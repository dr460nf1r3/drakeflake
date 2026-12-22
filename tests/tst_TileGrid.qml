import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/components"

Item {
    id: root

    width: 1000
    height: 600

    Component {
        id: gridComponent

        TileGrid {
            width: Kirigami.Units.gridUnit * 34

            Tile {
                objectName: "first"
            }

            Tile {
            }

            Tile {
            }

            Tile {
                objectName: "fourth"
            }
        }
    }

    TestCase {
        function test_columnsFollowTheWidth(): void {
            const grid = createTemporaryObject(gridComponent, root);
            compare(grid.columns, 3);
            grid.width = Kirigami.Units.gridUnit * 5;
            compare(grid.columns, 1);
        }

        function test_tilesShareTheRow(): void {
            const grid = createTemporaryObject(gridComponent, root);
            const first = findChild(grid, "first");
            const fourth = findChild(grid, "fourth");
            verify(first.showClickFeedback);
            tryVerify(() => fourth.y > first.y);
        }

        name: "TileGridTests"
        when: windowShown
    }
}
