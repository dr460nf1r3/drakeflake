import QtQuick
import QtQuick.Controls as Controls
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/pages"
import "../src/qml/pages/fleet/columns.js" as Columns

Item {
    id: root

    width: 2200
    height: 900

    FakeNodeFleet {
        id: fakeFleet
    }

    FakeApp {
        id: fakeApp

        fleetModel: fakeFleet
    }

    Component {
        id: pageComponent

        FleetPage {
            anchors.fill: parent
            app: fakeApp
        }
    }

    TestCase {
        function init(): void {
            root.width = 2200;
            fakeFleet.reset();
        }

        function opened(): var {
            const page = createTemporaryObject(pageComponent, root);
            verify(!!page, "FleetPage exists");
            waitForRendering(page);
            return page;
        }

        function rowOf(page: var, name: string): var {
            return findChild(page, "fleetRow_" + name);
        }

        function open(page: var, name: string): bool {
            return findChild(rowOf(page, name), "nodeDetails").visible;
        }

        function action(page: var, name: string): var {
            return page.actions.find(each => each.objectName === name);
        }

        function names(page: var): var {
            return page.shown.map(node => node.name);
        }

        function test_aClickOnARowTogglesItsDetails(): void {
            const page = opened();
            verify(!open(page, "alpha"));

            mouseClick(findChild(rowOf(page, "alpha"), "nodeName"));
            verify(open(page, "alpha"));
            mouseClick(findChild(rowOf(page, "beta"), "nodeName"));
            verify(open(page, "alpha") && open(page, "beta"), "several rows stay open");

            mouseClick(findChild(rowOf(page, "alpha"), "nodeName"));
            verify(!open(page, "alpha"));
            verify(open(page, "beta"));
        }

        function test_aControlInTheRowDoesNotToggle(): void {
            const page = opened();
            const alpha = rowOf(page, "alpha");

            mouseClick(findChild(alpha, "nodeSelect"));
            mouseClick(findChild(alpha, "nodeCheck"));
            mouseClick(findChild(alpha, "nodeTag_web"));

            verify(!open(page, "alpha"));
            compare(fakeFleet.checked, ["alpha"]);
            compare(page.selected, ["alpha"]);
            compare(page.tag, "web");
        }

        function test_enterOrSpaceOnAFocusedRowToggles(): void {
            const page = opened();
            const alpha = rowOf(page, "alpha");
            alpha.forceActiveFocus();

            keyClick(Qt.Key_Space);
            verify(open(page, "alpha"));
            compare(alpha.Accessible.name, "alpha, details shown");
            keyClick(Qt.Key_Return);
            verify(!open(page, "alpha"));
            compare(alpha.Accessible.name, "alpha, details hidden");
            compare(findChild(alpha, "nodeExpander").source, "go-next");
        }

        function test_enterOnAControlOfTheRowDoesNotToggle(): void {
            fakeFleet.nodes = [fakeFleet.row("alpha", 300, {
                    failed_units: ["nginx.service"]
                })];
            const page = opened();
            const alpha = rowOf(page, "alpha");

            for (const name of ["nodeSelect", "nodeCheck"]) {
                findChild(alpha, name).forceActiveFocus();
                keyClick(Qt.Key_Return);
                keyClick(Qt.Key_Enter);
                keyClick(Qt.Key_Return);
                verify(!open(page, "alpha"), "Enter on " + name + " opened the details");
            }

            page.toggleDetails("alpha");
            findChild(alpha, "nodeShowLog_nginx.service").forceActiveFocus();
            keyClick(Qt.Key_Return);
            verify(open(page, "alpha"), "Enter on the log button closed the details");
        }

        function test_aClickedRowTakesTheKeysAfterOneOfItsControls(): void {
            const page = opened();
            const alpha = rowOf(page, "alpha");
            findChild(alpha, "nodeSelect").forceActiveFocus();

            mouseClick(findChild(alpha, "nodeName"));
            verify(open(page, "alpha"));
            keyClick(Qt.Key_Return);
            verify(!open(page, "alpha"));
        }

        function test_rowDetailsAskForLogsAndTerminals(): void {
            fakeFleet.nodes = [fakeFleet.row("alpha", 300, {
                    failed_units: ["nginx.service"]
                }), fakeFleet.row("beta", 100)];
            const page = opened();
            mouseClick(findChild(rowOf(page, "alpha"), "nodeName"));
            mouseClick(findChild(rowOf(page, "beta"), "nodeName"));

            waitForRendering(page);
            mouseClick(findChild(rowOf(page, "alpha"), "nodeShowLog_nginx.service"));
            mouseClick(findChild(rowOf(page, "beta"), "nodeRowTerminal"));
            compare(fakeFleet.asked, ["alpha nginx.service", "terminal beta"]);
            verify(findChild(rowOf(page, "beta"), "nodeRemoteRefusal").visible);
            verify(!findChild(rowOf(page, "alpha"), "nodeRemoteRefusal").visible);

            fakeFleet.log = {
                node: "alpha",
                unit: "nginx.service",
                running: false,
                text: "alpha line",
                cut: false,
                error: ""
            };
            tryVerify(() => findChild(rowOf(page, "alpha"), "nodeLog").visible);
            verify(!findChild(rowOf(page, "beta"), "nodeLog").visible);
        }

        function test_expandAllThenCollapseAll(): void {
            const page = opened();
            const toggle = action(page, "fleetExpandAll");
            mouseClick(findChild(rowOf(page, "alpha"), "nodeName"));
            compare(toggle.text, "Expand All");

            toggle.trigger();
            verify(open(page, "alpha") && open(page, "beta") && open(page, "gamma"));
            compare(toggle.text, "Collapse All");

            toggle.trigger();
            verify(!open(page, "alpha") && !open(page, "beta") && !open(page, "gamma"));
        }

        function test_openRowsAndTheOrderSurviveARefresh(): void {
            const page = opened();
            mouseClick(findChild(rowOf(page, "beta"), "nodeName"));
            mouseClick(findChild(page, "fleetSort_uptime"));
            compare(names(page), ["beta", "alpha", "gamma"]);

            fakeFleet.nodes = [fakeFleet.row("gamma", null), fakeFleet.row("alpha", 300), fakeFleet.row("beta", 100)];
            waitForRendering(page);

            compare(names(page), ["beta", "alpha", "gamma"]);
            verify(open(page, "beta"));
            verify(!open(page, "alpha"));
        }

        function test_aSecondClickSortsDescendingAndUnknownStaysLast(): void {
            const page = opened();
            const header = findChild(page, "fleetSort_uptime");

            mouseClick(header);
            compare(names(page), ["beta", "alpha", "gamma"]);
            compare(header.Accessible.name, "Uptime, sorted ascending");
            mouseClick(header);
            compare(names(page), ["alpha", "beta", "gamma"]);
            compare(header.Accessible.name, "Uptime, sorted descending");
            mouseClick(findChild(page, "fleetSort_node"));
            compare(names(page), ["alpha", "beta", "gamma"]);
        }

        function test_equalKeysKeepTheOrderOfTheNames(): void {
            const rows = [fakeFleet.row("delta", 5), fakeFleet.row("beta", 5), fakeFleet.row("alpha", null)];

            compare(Columns.sorted(rows, "uptime", false).map(each => each.name), ["beta", "delta", "alpha"]);
            compare(Columns.sorted(rows, "uptime", true).map(each => each.name), ["beta", "delta", "alpha"]);
            compare(Columns.sorted(rows, "missing", false).map(each => each.name), ["alpha", "beta", "delta"]);
        }

        // Each width shows the columns that fit and keeps the action cell at the right edge.
        function checkFits(width: int): void {
            root.width = width;
            const page = opened();
            const table = findChild(page, "fleetTable");
            const alpha = rowOf(page, "alpha");
            waitForRendering(page);

            compare(table.contentWidth, table.width, "content width at " + width);
            for (const id of width < 700 ? ["node", "online"] : ["node", "online", "state"])
                verify(table.shown.includes(id), id + " is hidden at " + width);
            for (const column of Columns.columns()) {
                const button = findChild(page, "fleetSort_" + column.id);
                compare(button.visible, table.shown.includes(column.id), column.id + " header at " + width);
                if (!button.visible)
                    continue;
                const title = findChild(button, "fleetSortTitle");
                const icon = Kirigami.Units.iconSizes.small + Kirigami.Units.smallSpacing;
                verify(title.mapToItem(button, 0, 0).x + title.implicitWidth + icon <= button.width, column.id + " header is cut at " + width);
                compare(title.elide, Text.ElideNone);
            }
            for (const name of ["nodeSelect", "nodeExpander", "nodeName", "nodeReach", "nodeCheck", "nodeRowTerminal"]) {
                const item = findChild(alpha, name);
                verify(item.visible, name + " is hidden at " + width);
                verify(item.mapToItem(table, 0, 0).x + item.width <= table.width, name + " lies beyond the edge at " + width);
            }
            const terminal = findChild(alpha, "nodeRowTerminal");
            compare(table.width - terminal.mapToItem(table, terminal.width, 0).x, Kirigami.Units.largeSpacing, "gap at the right edge at " + width);
            for (const column of Columns.columns())
                verify(Columns.alwaysShown(column.id) || findChild(alpha, "nodeValue_" + column.id) !== null, column.id + " has no value in the details");
            compare(findChild(alpha, "nodeValue_kernel").text.indexOf("Kernel: "), 0);
            root.width = 2200;
        }

        function test_theTableFitsTheSmallestWindow(): void {
            checkFits(440);
        }

        function test_theTableFitsSevenHundredPixels(): void {
            checkFits(700);
        }

        function test_theTableFitsAThousandPixels(): void {
            checkFits(1000);
        }

        function test_theTableFitsFourteenHundredPixels(): void {
            checkFits(1400);
        }

        function test_theTableShowsEveryFilledColumnAtTwentyTwoHundredPixels(): void {
            checkFits(2200);
            root.width = 2200;
            const page = opened();
            const table = findChild(page, "fleetTable");
            const filled = Columns.columns().map(column => column.id).filter(column => Columns.filled(column, table.rows));
            verify(filled.length < Columns.columns().length);
            compare(table.shown, filled);
            root.width = 2200;
        }

        function test_aNarrowTableHidesLowerColumnsFirst(): void {
            const widths = {};
            for (const column of Columns.priority())
                widths[column] = 100;
            compare(Columns.fitting(widths, 0, 10, []), ["node", "online"]);
            compare(Columns.fitting(widths, 550, 10, []), ["node", "online", "state", "failed", "sync"]);
            widths.failed = 1000;
            compare(Columns.fitting(widths, 1000, 10, []), ["node", "online", "state", "sync"], "a column showed below a hidden one");
        }

        function test_aColumnWithoutAValueInAnyRowIsHidden(): void {
            const widths = {};
            for (const column of Columns.priority())
                widths[column] = 100;
            const unread = {
                name: "alpha",
                target: "",
                reach: "unknown",
                in_sync: ""
            };
            const read = Object.assign({}, unread, {
                tags: ["web"],
                reach: "online",
                kernel: "6.18"
            });
            compare(Columns.fitting(widths, 9999, 10, [unread]), ["node", "target", "online", "state", "checked"]);
            const shown = Columns.fitting(widths, 9999, 10, [unread, read]);
            verify(["tags", "failed", "kernel"].every(column => shown.includes(column)));
            verify(!shown.includes("nixpkgs"));
        }

        function test_aSortedColumnThatIsHiddenKeepsTheOrder(): void {
            root.width = 2200;
            const page = opened();
            mouseClick(findChild(page, "fleetSort_uptime"));
            compare(names(page), ["beta", "alpha", "gamma"]);

            root.width = 700;
            waitForRendering(page);
            verify(!findChild(page, "fleetSort_uptime").visible);
            compare(names(page), ["beta", "alpha", "gamma"]);
            for (const column of Columns.columns()) {
                const button = findChild(page, "fleetSort_" + column.id);
                verify(!button.visible || button.Accessible.name.startsWith("Sort by"), column.id + " claims the sort");
            }
            root.width = 2200;
        }

        function test_theActionsDoNotToggleTheRow(): void {
            root.width = 700;
            fakeFleet.nodes = [fakeFleet.row("alpha", 300, {
                    rollback: {
                        target: "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-test",
                        goal: "switch",
                        recorded_at: 1
                    }
                }), fakeFleet.row("gamma", null, {
                    target: ""
                })];
            const page = opened();
            const alpha = rowOf(page, "alpha");

            mouseClick(findChild(alpha, "nodeCheck"));
            mouseClick(findChild(alpha, "nodeRowTerminal"));
            verify(findChild(alpha, "nodeRollback").visible);
            verify(!open(page, "alpha"), "an action opened the details");
            compare(fakeFleet.checked, ["alpha"]);
            compare(fakeFleet.asked, ["terminal alpha"]);
            verify(!findChild(rowOf(page, "gamma"), "nodeRowTerminal").visible, "a local only node offers a terminal");
            verify(!findChild(rowOf(page, "gamma"), "nodeRollback").visible);
            root.width = 2200;
        }

        // The details name the roll back target as text and leave the buttons to the action cell.
        function test_theDetailsHoldNoActionButtons(): void {
            fakeFleet.nodes = [fakeFleet.row("alpha", 300, {
                    rollback: {
                        target: "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-test",
                        goal: "switch",
                        recorded_at: 1
                    }
                })];
            const page = opened();
            const details = findChild(rowOf(page, "alpha"), "nodeDetails");
            mouseClick(findChild(rowOf(page, "alpha"), "nodeName"));

            verify(findChild(details, "nodeRollbackTarget").visible);
            compare(findChild(details, "nodeDetailsRollback"), null);
            compare(findChild(details, "nodeOpenTerminal"), null);
        }

        // A node being checked shows a busy mark the size of the icons beside it.
        function test_theCheckOfARowShowsASmallBusyMark(): void {
            fakeFleet.nodes = [fakeFleet.row("alpha", 300, {
                    checking: true
                })];
            const page = opened();
            const busy = findChild(rowOf(page, "alpha"), "nodeCheckBusy");

            verify(busy.visible);
            verify(!findChild(rowOf(page, "alpha"), "nodeCheck").visible);
            verify(busy.height <= Kirigami.Units.iconSizes.sizeForLabels, "busy mark " + busy.height);
        }

        function test_theOnlineCellHoldsAFailedCheckThatRunsAgain(): void {
            fakeFleet.nodes = [fakeFleet.row("alpha", 300, {
                    reach: "failed",
                    checking: true
                })];
            const page = opened();
            const cell = findChild(rowOf(page, "alpha"), "nodeReach").parent;

            verify(cell.width >= cell.implicitWidth, "the cell has " + cell.width + " and needs " + cell.implicitWidth);
        }

        // The refusal shows in the details, so the row opens for it.
        function test_aRefusedTerminalOpensTheDetails(): void {
            const page = opened();

            mouseClick(findChild(rowOf(page, "beta"), "nodeRowTerminal"));

            verify(open(page, "beta"));
            verify(findChild(rowOf(page, "beta"), "nodeRemoteRefusal").visible);
        }

        function test_aTagInTheDetailsFilters(): void {
            root.width = 700;
            const page = opened();
            mouseClick(findChild(rowOf(page, "alpha"), "nodeName"));
            waitForRendering(page);
            mouseClick(findChild(rowOf(page, "alpha"), "nodeValueTag_web"));

            compare(page.tag, "web");
            root.width = 2200;
        }

        name: "FleetTable"
        when: windowShown
    }
}
