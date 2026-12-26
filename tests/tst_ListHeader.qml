import QtQuick
import QtQuick.Layouts
import QtTest

import "../src/qml/components"

Item {
    id: root

    property bool noticed: false

    width: 300
    height: 200

    ListView {
        id: list

        anchors.fill: parent
        model: 40

        header: ListHeader {
            Rectangle {
                Layout.fillWidth: true
                implicitHeight: 30
            }

            Rectangle {
                Layout.fillWidth: true
                implicitHeight: 50
                visible: root.noticed
            }
        }
        delegate: Item {
            width: 300
            height: 40
        }
    }

    TestCase {
        function init(): void {
            root.noticed = false;
            tryCompare(list.headerItem, "height", 30);
            list.positionViewAtBeginning();
        }

        function test_aGrownHeaderIsSeenFromItsTop(): void {
            compare(list.contentY, -30);
            root.noticed = true;
            tryCompare(list.headerItem, "height", 80);
            tryCompare(list, "contentY", -80);

            root.noticed = false;
            tryCompare(list.headerItem, "height", 30);
            tryCompare(list, "contentY", -30);
        }

        function test_thePartOfTheHeaderInSightStays(): void {
            root.noticed = true;
            tryCompare(list.headerItem, "height", 80);
            list.contentY = -65;
            root.noticed = false;
            tryCompare(list.headerItem, "height", 30);
            wait(50);
            compare(list.contentY, -15);
            root.noticed = true;
            tryCompare(list.headerItem, "height", 80);
            wait(50);
            compare(list.contentY, -65);
        }

        function test_aScrolledListKeepsItsPlace(): void {
            list.contentY = 400;
            root.noticed = true;
            tryCompare(list.headerItem, "height", 80);
            wait(50);
            compare(list.contentY, 400);
        }

        name: "ListHeader"
        when: windowShown
    }
}
