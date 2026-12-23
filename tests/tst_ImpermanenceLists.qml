import QtQuick
import QtTest

import "../src/qml/pages/impermanence"

Item {
    id: root

    width: 600
    height: 400

    QtObject {
        id: fakeModel

        property bool scanning: false
        property bool scanned: true
        property bool compared: false
        property string file_system: "btrfs"
        property var ephemeral_total: ({
                size: 10,
                files: 2
            })
        property string toggled: ""
        property var ephemeral: ["/etc", "/root"].map(path => ({
                    path: path,
                    name: path,
                    kind: "dir",
                    depth: 0,
                    expandable: true,
                    expanded: false,
                    denied: false,
                    size: 5,
                    files: 1
                }))

        function toggle(path: string): void {
            fakeModel.toggled = path;
        }
    }

    Component {
        id: listComponent

        EphemeralList {
            width: root.width
            height: root.height
            model: fakeModel
        }
    }

    TestCase {
        function test_theKeyboardOpensAFolder(): void {
            const page = createTemporaryObject(listComponent, root);
            const list = findChild(page, "ephemeralList");
            tryCompare(list, "count", 2);
            compare(list.currentIndex, -1);
            list.forceActiveFocus(Qt.TabFocusReason);
            keyClick(Qt.Key_Down);
            keyClick(Qt.Key_Down);
            verify(findChild(list.currentItem.background, "focusFrame").visible);
            keyClick(Qt.Key_Return);
            compare(fakeModel.toggled, "/root");
        }

        name: "ImpermanenceLists"
        when: windowShown
    }
}
