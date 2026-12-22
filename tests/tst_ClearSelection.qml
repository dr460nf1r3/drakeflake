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

    TestCase {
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
