import QtQuick
import QtQuick.Controls as Controls
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/pages"

Item {
    id: root

    width: 1400
    height: 600

    FakeNodeFleet {
        id: fakeFleet
    }

    QtObject {
        id: fakeApp

        property var fleetModel: fakeFleet
    }

    Component {
        id: pageComponent

        FleetPage {
            anchors.fill: parent
            app: fakeApp
        }
    }

    TestCase {
        readonly property var record: ({
                target: "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-test",
                goal: "switch",
                recorded_at: 1
            })

        function init(): void {
            fakeFleet.reset();
        }

        function opened(): var {
            const page = createTemporaryObject(pageComponent, root);
            verify(!!page, "FleetPage exists");
            waitForRendering(page);
            return page;
        }

        function button(page: var, node: string, name: string): var {
            return findChild(findChild(page, "fleetRow_" + node), name);
        }

        function xOf(page: var, item: var): real {
            return item.mapToItem(findChild(page, "fleetTable"), 0, 0).x;
        }

        // The last button ends one row margin before the table edge, as the check box starts one after it.
        function checkRightEdge(page: var): void {
            const table = findChild(page, "fleetTable");
            const terminal = button(page, "alpha", "nodeRowTerminal");
            verify(terminal.visible);
            const gap = table.width - xOf(page, terminal) - terminal.width;
            verify(gap >= 0, "the last button lies beyond the edge by " + -gap);
            verify(gap <= Kirigami.Units.largeSpacing + 0.5, "the gap after the last button is " + gap);
            const select = button(page, "alpha", "nodeSelect");
            verify(Math.abs(xOf(page, select) - gap) <= 0.5, "the margins differ: " + xOf(page, select) + " and " + gap);
        }

        // Fusion's scroll bar takes clicks even while it is transparent.
        function test_theScrollBarNeverCoversTheButtons(): void {
            const short = opened();
            verify(!findChild(short, "fleetTable").Controls.ScrollBar.vertical.visible, "a table that fits has a scroll bar");
            short.destroy();

            fakeFleet.nodes = Array.from({
                length: 60
            }, (_, index) => fakeFleet.row("node" + String(index).padStart(2, "0"), 300));
            const page = opened();
            const table = findChild(page, "fleetTable");
            const bar = table.Controls.ScrollBar.vertical;
            const terminal = button(page, "node00", "nodeRowTerminal");

            tryVerify(() => bar.visible);
            tryVerify(() => xOf(page, terminal) + terminal.width <= xOf(page, bar), 5000, "the scroll bar covers the last button");
            mouseClick(terminal, terminal.width - 1, terminal.height / 2);
            compare(fakeFleet.asked, ["terminal node00"]);
        }

        function test_theButtonsEndAtTheRowMarginWithoutARecord(): void {
            const page = opened();
            const table = findChild(page, "fleetTable");

            checkRightEdge(page);
            compare(button(page, "alpha", "nodeRollback").parent.visible, false, "a roll back slot without any record");
            compare(table.measured.actions, table.actionSlot * 2 + table.actionSpacing);
        }

        function test_theButtonsEndAtTheRowMarginWithARecord(): void {
            const plain = opened();
            const check = xOf(plain, button(plain, "alpha", "nodeCheck"));
            const terminal = xOf(plain, button(plain, "alpha", "nodeRowTerminal"));
            plain.destroy();

            fakeFleet.nodes = [fakeFleet.row("alpha", 300, {
                    rollback: record
                }), fakeFleet.row("beta", 100)];
            const page = opened();

            checkRightEdge(page);
            const rollback = button(page, "alpha", "nodeRollback");
            verify(rollback.visible);
            verify(xOf(page, rollback) < xOf(page, button(page, "alpha", "nodeCheck")), "roll back is not leftmost");
            compare(xOf(page, button(page, "alpha", "nodeCheck")), check, "the check moved");
            compare(xOf(page, button(page, "alpha", "nodeRowTerminal")), terminal, "the terminal moved");
            verify(!button(page, "beta", "nodeRollback").visible);
            compare(xOf(page, button(page, "beta", "nodeCheck")), check, "a row without a record moved its check");
        }

        // A node that cannot log in leaves its slot empty, so the check stays in its column.
        function test_aMissingTerminalKeepsItsSlot(): void {
            fakeFleet.nodes = [fakeFleet.row("alpha", 300), fakeFleet.row("gamma", null, {
                    target: ""
                })];
            const page = opened();

            verify(!button(page, "gamma", "nodeRowTerminal").visible);
            compare(xOf(page, button(page, "gamma", "nodeCheck")), xOf(page, button(page, "alpha", "nodeCheck")));
        }

        function test_theTerminalIsAFlatActionIcon(): void {
            const page = opened();
            const terminal = button(page, "alpha", "nodeRowTerminal");

            compare(terminal.icon.name, "dialog-scripts");
            verify(!terminal.checkable && !terminal.checked && !terminal.down);
            compare(terminal.width, button(page, "alpha", "nodeCheck").width);
        }

        function test_theIconsOfARowKeepTheirSize(): void {
            const page = opened();

            for (const name of ["nodeCheck", "nodeRowTerminal"])
                compare(button(page, "alpha", name).contentItem.width, Kirigami.Units.iconSizes.sizeForLabels, name);
        }

        // Only a node with disks that is not this machine can be installed. The button is leftmost.
        function test_theInstallButtonOpensTheSheetForItsNodeOnly(): void {
            fakeFleet.nodes = [fakeFleet.row("alpha", 300, {
                    bootstrappable: true
                }), fakeFleet.row("beta", 100)];
            const page = opened();
            const table = findChild(page, "fleetTable");
            const install = button(page, "alpha", "nodeBootstrap");

            checkRightEdge(page);
            verify(install.visible);
            compare(install.icon.name, "run-install");
            verify(xOf(page, install) < xOf(page, button(page, "alpha", "nodeCheck")), "install is not left of the check");
            verify(!button(page, "beta", "nodeBootstrap").visible);
            compare(table.measured.actions, table.actionSlot * 3 + table.actionSpacing * 2);

            mouseClick(install);
            tryCompare(page.bootstrapSheet, "opened", true);
            compare(fakeFleet.asked, ["bootstrap alpha"]);
            compare(page.bootstrapSheet.node, "alpha");
        }

        function test_theRowButtonsWaitWhileTheHiveIsReadAgain(): void {
            fakeFleet.nodes = [fakeFleet.row("alpha", 300, {
                    rollback: record,
                    bootstrappable: true
                })];
            const page = opened();
            const install = button(page, "alpha", "nodeBootstrap");
            const check = button(page, "alpha", "nodeCheck");
            const rollback = button(page, "alpha", "nodeRollback");

            verify(check.enabled && rollback.enabled && install.enabled);
            fakeFleet.loading = true;
            verify(check.visible && rollback.visible, "the kept row lost its buttons");
            verify(!check.enabled, "check stays enabled while the hive is read again");
            verify(!rollback.enabled, "roll back stays enabled while the hive is read again");
            verify(!install.enabled, "install stays enabled while the hive is read again");
            fakeFleet.loading = false;
            verify(check.enabled && rollback.enabled && install.enabled);
        }

        // The model starts no check while one of these holds the operation slot, and says nothing.
        function test_checksWaitForARunningFleetOperation_data(): var {
            return [
                {
                    tag: "deploying",
                    value: true
                },
                {
                    tag: "rollback",
                    value: {
                        running: true
                    }
                },
                {
                    tag: "bootstrap",
                    value: {
                        running: true
                    }
                }
            ];
        }

        function test_checksWaitForARunningFleetOperation(data: var): void {
            const page = opened();
            const all = page.actions.find(each => each.objectName === "fleetCheckAll");
            const check = button(page, "alpha", "nodeCheck");
            verify(all.enabled && check.enabled);

            fakeFleet[data.tag] = data.value;

            verify(!all.enabled, "Check all does nothing now");
            verify(!check.enabled, "the check of a row does nothing now");
        }

        function test_noInstallSlotWithoutAnInstallableNode(): void {
            const page = opened();

            compare(button(page, "alpha", "nodeBootstrap").parent.visible, false);
        }

        name: "FleetActions"
        when: windowShown
    }
}
