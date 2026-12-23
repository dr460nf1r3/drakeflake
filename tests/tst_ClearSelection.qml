import QtQuick
import QtTest
import Qt.labs.qmlmodels

import "../src/qml/components"

Item {
    id: root

    width: 200
    height: 400

    TableModel {
        id: table

        rows: [
            {
                name: "a"
            },
            {
                name: "b"
            },
            {
                name: "c"
            }
        ]

        TableModelColumn {
            display: "name"
        }
    }

    ListView {
        id: view

        anchors.fill: parent
        currentIndex: -1
        model: table

        delegate: Rectangle {
            height: 20
        }
    }

    ClearSelection {
        view: view
    }

    ListModel {
        id: entries
    }

    ListView {
        id: found

        width: root.width
        height: root.height
        currentIndex: -1
        reuseItems: true
        model: entries

        delegate: Rectangle {
            required property string name
            required property string value

            height: 20
        }
    }

    ClearSelection {
        view: found
        role: "name"
    }

    TestCase {
        function show(names: var): void {
            entries.clear();
            for (const name of names)
                entries.append({
                    name,
                    value: "old"
                });
            found.forceLayout();
        }

        function test_rowsThatReplaceThePickedOneAreNotPicked(): void {
            show(["a", "b"]);
            found.currentIndex = 0;
            entries.remove(1);
            compare(found.currentIndex, 0);
            entries.remove(0);
            entries.append({
                name: "x",
                value: "old"
            });
            found.forceLayout();
            compare(found.currentIndex, -1);
        }

        function test_anotherEntryInThePickedRowIsNotPicked(): void {
            show(["a", "b", "c"]);
            found.currentIndex = 1;
            entries.setProperty(1, "name", "x");
            tryCompare(found, "currentIndex", -1);
            found.currentIndex = 1;
            compare(found.currentIndex, 1);
        }

        function test_aNewValueKeepsTheSelection(): void {
            show(["a", "b", "c"]);
            found.currentIndex = 1;
            entries.setProperty(1, "value", "new");
            wait(50);
            compare(found.currentIndex, 1);
        }

        function test_movingThroughTheRowsKeepsTheSelection(): void {
            show(["a", "b", "c"]);
            found.currentIndex = 0;
            found.incrementCurrentIndex();
            found.incrementCurrentIndex();
            wait(50);
            compare(found.currentIndex, 2);
        }

        function test_aResetClearsTheSelection(): void {
            view.model = table;
            view.currentIndex = 2;
            table.rows = [
                {
                    name: "x"
                },
                {
                    name: "y"
                },
                {
                    name: "z"
                }
            ];
            compare(view.currentIndex, -1);
        }

        function test_anotherModelClearsTheSelection(): void {
            view.model = table;
            view.currentIndex = 1;
            view.model = ["p", "q", "r"];
            compare(view.currentIndex, -1);
            view.model = table;
        }

        function test_rowsAddedKeepTheSelection(): void {
            view.model = table;
            view.currentIndex = 1;
            table.appendRow({
                name: "more"
            });
            compare(view.currentIndex, 1);
        }

        name: "ClearSelectionTests"
        when: windowShown
    }
}
