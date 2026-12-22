import QtQuick
import QtTest

import "../src/qml/pages/fleet"

Item {
    id: root

    readonly property var record: ({
            target: "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-test",
            goal: "switch",
            recorded_at: 1766300000
        })

    width: 800
    height: 600

    Component {
        id: rowComponent

        NodeTableRow {
            tableWidth: 600
            expanded: true
        }
    }

    SignalSpy {
        id: rollbackSpy

        signalName: "rollbackRequested"
    }

    TestCase {
        function node(overrides: var): var {
            return Object.assign({
                name: "alpha",
                target: "root@192.0.2.11",
                tags: [],
                system: "x86_64-linux",
                this_machine: false,
                deployable: true,
                health: "",
                health_reasons: [],
                unrecorded: false,
                rollback: null
            }, overrides || {});
        }

        function rowWith(data: var): var {
            const row = createTemporaryObject(rowComponent, root, {
                modelData: data
            });
            verify(!!row, "NodeTableRow exists");
            return row;
        }

        function test_aNodeWithoutHealthOrRecordShowsNothing(): void {
            const row = rowWith(node());

            verify(!findChild(row, "nodeHealth").visible);
            verify(!findChild(row, "nodeRollback").visible);
            verify(!findChild(row, "nodeUnrecorded").visible);
        }

        function test_aHealthyNodeSaysSo(): void {
            const tag = findChild(rowWith(node({
                health: "healthy"
            })), "nodeHealth");

            verify(tag.visible);
            compare(tag.text, "healthy after the deploy");
        }

        function test_anUnhealthyNodeListsItsReasonsAsPlainText(): void {
            const row = rowWith(node({
                health: "unhealthy",
                health_reasons: [
                    {
                        reason: "other_system",
                        detail: "/nix/store/<b>x</b>-system"
                    },
                    {
                        reason: "new_failed_units",
                        detail: "nginx.service"
                    }
                ]
            }));

            compare(findChild(row, "nodeHealth").text, "not healthy after the deploy");
            const first = findChild(row, "nodeHealthReason_0");
            compare(first.textFormat, Text.PlainText);
            compare(first.text, "runs another system than the deploy built: /nix/store/<b>x</b>-system");
            compare(findChild(row, "nodeHealthReason_1").text, "units that failed after the deploy: nginx.service");
        }

        function test_aRecordOffersTheRollBackWithIt(): void {
            const row = rowWith(node({
                rollback: root.record
            }));
            const button = findChild(row, "nodeRollback");
            rollbackSpy.target = row;
            rollbackSpy.clear();

            verify(button.visible);
            verify(button.enabled);
            button.clicked();
            compare(rollbackSpy.count, 1);
            compare(rollbackSpy.signalArguments[0][0], "alpha");
            compare(rollbackSpy.signalArguments[0][1].target, root.record.target);
            compare(findChild(row, "nodeRollbackTarget").text, "Roll back target: " + root.record.target);
        }

        function test_noRollBackWhileAFleetOperationRuns(): void {
            const row = rowWith(node({
                rollback: root.record
            }));

            row.deploying = true;
            verify(!findChild(row, "nodeRollback").enabled);
            row.deploying = false;
            row.rollingBack = true;
            verify(!findChild(row, "nodeRollback").enabled);
            row.rollingBack = false;
            row.bootstrapping = true;
            verify(!findChild(row, "nodeRollback").enabled);
        }

        function test_anUnrecordedNodeSaysWhy(): void {
            const note = findChild(rowWith(node({
                unrecorded: true
            })), "nodeUnrecorded");

            verify(note.visible);
            verify(note.text.indexOf("could not be read before the deploy") > 0);
        }

        function test_aRecordOfAnEarlierDeploySaysSo(): void {
            const note = findChild(rowWith(node({
                rollback: Object.assign({
                    earlier: true
                }, root.record)
            })), "nodeUnrecorded");

            verify(note.visible);
            verify(note.text.indexOf("from an earlier one") > 0);
        }

        name: "NodeHealth"
        when: windowShown
    }
}
