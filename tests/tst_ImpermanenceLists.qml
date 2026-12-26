import QtQuick
import QtTest

import "../src/qml/pages/impermanence"

Item {
    id: root

    width: 600
    height: 400

    FakeModel {
        id: fakeModel

        property bool scanning: false
        property bool scanned: true
        property bool compared: false
        property string file_system: "btrfs"
        property var ephemeral_total: fakeModel.like("ephemeral_total", {
            size: 10,
            files: 2,
            hidden: 0
        })
        property string toggled: ""
        property string scope: "system"
        property var persisted: [entry("/etc/ssh", true, "hosts/base.nix"), entry("/var/lib", true, ""), entry("/root", false, "")]
        readonly property var first: fakeModel.start[0]
        property var ephemeral: fakeModel.start
        readonly property var start: ["/etc", "/root"].map(path => ({
                    path: path,
                    name: path,
                    kind: "dir",
                    depth: 0,
                    expandable: true,
                    expanded: false,
                    denied: false,
                    size: 5,
                    files: 1,
                    hidden: 0
                }))

        function entry(path: string, locked: bool, source: string): var {
            return {
                path: path,
                kind: "dir",
                storage: "/persist",
                source: source,
                state: "",
                scope: "system",
                user: "",
                locked: locked,
                option: "environment.persistence",
                entry: path
            };
        }

        function toggle(path: string): void {
            fakeModel.toggled = path;
        }

        of: "PersistenceModel"
        helpers: ["toggled", "first", "start", "entry"]
    }

    Component {
        id: listComponent

        EphemeralList {
            width: root.width
            height: root.height
            model: fakeModel
        }
    }

    Component {
        id: persistedComponent

        PersistedList {
            width: root.width
            height: root.height
            model: fakeModel
        }
    }

    SignalSpy {
        id: scanSpy

        signalName: "scanRequested"
    }

    TestCase {
        function init(): void {
            fakeModel.ephemeral = fakeModel.start;
        }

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

        function folders(count: int, hidden: int): var {
            return Array.from({
                length: count
            }, (_, at) => Object.assign({}, fakeModel.first, {
                    path: "/folder" + at,
                    name: "folder" + at,
                    hidden: hidden
                }));
        }

        function test_aChangedListKeepsItsPlace(): void {
            const page = createTemporaryObject(listComponent, root);
            const list = findChild(page, "ephemeralList");
            fakeModel.ephemeral = folders(200, 0);
            tryCompare(list, "count", 200);
            list.forceActiveFocus();
            list.currentIndex = 100;
            tryVerify(() => list.contentY > 0 && !list.moving);
            wait(300);
            const before = list.contentY;
            const opened = folders(200, 0);
            opened.splice(101, 0, Object.assign({}, opened[0], {
                path: "/folder100/inner",
                depth: 1
            }));
            fakeModel.ephemeral = opened;
            wait(300);
            compare(list.currentIndex, 100);
            fuzzyCompare(list.contentY, before, 1);
        }

        function test_aLockedEntrySaysWhyItStays(): void {
            const page = createTemporaryObject(persistedComponent, root);
            const list = findChild(page, "persistedList");
            tryCompare(list, "count", 3);
            tryVerify(() => list.itemAtIndex(2) !== null);
            const origin = index => findChild(list.itemAtIndex(index), "persistedOrigin");
            verify(origin(0).text.includes("hosts/base.nix. Only a change of that file"));
            verify(origin(1).text.includes("Only a change there"));
            verify(!origin(0).truncated);
            verify(!origin(2).text.includes("Only"));
            verify(!findChild(list.itemAtIndex(0), "unpersist").enabled);
            verify(findChild(list.itemAtIndex(2), "unpersist").enabled);
        }

        function test_theEmptyListOffersTheScan(): void {
            const page = createTemporaryObject(listComponent, root);
            scanSpy.target = page;
            fakeModel.scanned = false;
            fakeModel.ephemeral = [];
            const card = findChild(page, "ephemeralList").parent.parent;
            card.hintAction.trigger();
            compare(scanSpy.count, 1);
            fakeModel.scanned = true;
            verify(!card.hintAction.enabled);
        }

        function test_entriesTheScanLeftOutAreNamed(): void {
            const page = createTemporaryObject(listComponent, root);
            const list = findChild(page, "ephemeralList");
            fakeModel.ephemeral = folders(1, 300);
            tryVerify(() => list.itemAtIndex(0) !== null);
            verify(findChild(list.itemAtIndex(0), "ephemeralSize").text.endsWith("300 entries not listed"));
        }

        name: "ImpermanenceLists"
        when: windowShown
    }
}
