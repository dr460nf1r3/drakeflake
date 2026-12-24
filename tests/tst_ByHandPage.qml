import QtQuick
import QtTest

import "../src/qml/pages/installed"

Item {
    id: root

    property var staged: []
    property string removed: ""
    property var leaving: []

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
            if (root.leaving.includes(attr))
                return "remove";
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

        function test_aStagedRemovalIsNamed(): void {
            root.staged = [];
            root.leaving = ["hello"];
            const page = createTemporaryObject(pageComponent, root);
            const list = findChild(page, "byHandList");
            tryVerify(() => list.itemAtIndex(0) !== null);
            const tag = findChild(list.itemAtIndex(0), "byHandState");
            verify(tag.visible);
            compare(tag.text, "staged for removal");
            root.leaving = [];
        }

        // Last, since it empties the list.
        function test_zNothingIsExplainedForAnEmptyList(): void {
            const page = createTemporaryObject(pageComponent, root);
            verify(findChild(page, "byHandIntro").visible);
            fakeInstalled.by_hand = [];
            verify(!findChild(page, "byHandIntro").visible);
        }

        name: "ByHandPage"
        when: windowShown
    }
}
