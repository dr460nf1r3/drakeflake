import QtQuick
import QtTest

import "../src/qml/pages/fleet"

Item {
    id: root

    width: 800
    height: 600

    Component {
        id: rowComponent

        NodeTableRow {
            tableWidth: 600
        }
    }

    TestCase {
        function node(overrides: var): var {
            return Object.assign({
                name: "alpha",
                target: "root@192.0.2.11",
                tags: [],
                system: "x86_64-linux",
                this_machine: false,
                checkable: true,
                checking: false,
                reach: "unchecked",
                checked_at: 0
            }, overrides || {});
        }

        function rowWith(data: var): var {
            const row = createTemporaryObject(rowComponent, root, {
                modelData: data
            });
            verify(!!row, "NodeTableRow exists");
            return row;
        }

        function shown(row: var, name: string): bool {
            const found = findChild(row, name);
            return found !== null && found.visible;
        }

        function test_aNodeNeverCheckedSaysSo(): void {
            const row = rowWith(node());

            verify(shown(row, "nodeUnchecked"));
            compare(findChild(row, "nodeUnchecked").text, "not checked yet");
            verify(!shown(row, "nodeChecking"));
            verify(!shown(row, "nodeCheckingBusy"));
            verify(!shown(row, "nodeReach"));
        }

        function test_aFirstCheckReplacesNotCheckedYet(): void {
            const row = rowWith(node({
                checking: true
            }));

            verify(shown(row, "nodeChecking"));
            verify(shown(row, "nodeCheckingBusy"));
            verify(findChild(row, "nodeCheckingBusy").running);

            const busy = findChild(row, "nodeCheckingBusy");
            const tag = findChild(row, "nodeChecking");
            waitForRendering(row);
            fuzzyCompare(busy.mapToItem(row, 0, busy.height / 2).y, tag.mapToItem(row, 0, tag.height / 2).y, 1);
            verify(!shown(row, "nodeUnchecked"));
        }

        function test_theOldStatusStaysWhileTheNodeIsCheckedAgain(): void {
            const row = rowWith(node({
                checking: true,
                reach: "online",
                state: "running",
                checked_at: 1797000000
            }));

            verify(shown(row, "nodeChecking"));
            verify(shown(row, "nodeReach"));
            compare(findChild(row, "nodeReach").text, "online");
            verify(findChild(row, "nodeChecked").text.length > 0);
            verify(!shown(row, "nodeUnchecked"));
        }

        function test_aCheckedNodeShowsOnlyItsStatus(): void {
            const row = rowWith(node({
                reach: "offline",
                checked_at: 1797000000
            }));

            verify(shown(row, "nodeReach"));
            verify(!shown(row, "nodeChecking"));
            verify(!shown(row, "nodeCheckingBusy"));
            verify(!shown(row, "nodeUnchecked"));
        }

        name: "NodeChecking"
        when: windowShown
    }
}
