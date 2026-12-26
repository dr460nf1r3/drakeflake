import QtQuick
import QtTest

import "../src/qml/main"

Item {
    id: root

    width: 200
    height: 200

    ListModel {
        id: names
    }

    ListView {
        id: list

        anchors.fill: parent
        currentIndex: -1
        model: names

        delegate: Item {
            required property string name

            width: 200
            height: 80
        }
    }

    RowMarker {
        id: marker
    }

    TestCase {
        function init(): void {
            names.clear();
            list.currentIndex = -1;
        }

        function test_theRowIsMarkedAndInView(): void {
            for (const name of ["a", "b", "c"])
                names.append({
                    name: name
                });
            marker.mark(list, "c");
            tryCompare(list, "currentIndex", 2);
            compare(list.contentY, 40);
        }

        function test_aRowThatComesLaterIsStillMarked(): void {
            marker.mark(list, "late");
            wait(120);
            names.append({
                name: "late"
            });
            tryCompare(list, "currentIndex", 0);
        }

        name: "RowMarker"
        when: windowShown
    }
}
