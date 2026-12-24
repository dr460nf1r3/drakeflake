import QtQuick
import QtTest

import "../src/qml/pages/installed"

Item {
    id: root

    property var staged: []
    property string removed: ""

    width: 800
    height: 600

    QtObject {
        id: fakeInstalled

        property var by_hand: [
            {
                element: "hello",
                name: "hello",
                version: "2.12",
                attr: "hello"
            },
            {
                element: "tool",
                name: "tool",
                version: "1.0",
                attr: "tool"
            }
        ]

        function load_by_hand(): void {
        }

        function remove_by_hand(element: string): string {
            root.removed = element;
            return "busy <now>";
        }
    }

    QtObject {
        id: fakeChanges

        property int revision: 0

        function package_state(attr: string): string {
            return root.staged.includes(attr) ? "add" : "";
        }

        function stage_package(attr: string, add: bool): string {
            root.staged = [attr];
            fakeChanges.revision++;
            return "";
        }
    }

    QtObject {
        id: fakePackages

        readonly property int revision: 0

        function is_known(attr: string): bool {
            return attr === "hello";
        }
    }

    QtObject {
        id: fakeApp

        readonly property var installedModel: fakeInstalled
        readonly property var changeModel: fakeChanges
        readonly property var packageModel: fakePackages
        readonly property var systemModel: ({
                running: false
            })
        readonly property var pageStack: null
    }

    Component {
        id: pageComponent

        ByHandPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        function test_onlyAPackageOfNixpkgsCanBeAdded(): void {
            const page = createTemporaryObject(pageComponent, root);
            const list = findChild(page, "byHandList");
            tryVerify(() => list.itemAtIndex(1) !== null);
            const hello = list.itemAtIndex(0);
            const tool = list.itemAtIndex(1);

            verify(!findChild(tool, "byHandAdd").visible);
            verify(findChild(tool, "byHandUnknown").visible);

            findChild(hello, "byHandAdd").clicked();
            compare(root.staged, ["hello"]);
            verify(findChild(hello, "byHandState").visible);
            verify(!findChild(hello, "byHandAdd").visible);

            findChild(tool, "byHandRemove").clicked();
            compare(root.removed, "tool");
            verify(findChild(page, "byHandError").visible);
            verify(findChild(page, "byHandError").text.includes("&lt;now&gt;"));
        }

        name: "ByHandPage"
        when: windowShown
    }
}
