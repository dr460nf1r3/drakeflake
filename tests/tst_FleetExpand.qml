import QtQuick
import QtTest

import "../src/qml/pages"

// Open details can be taller than the page. The table then creates no row below the view, so the
// expanded state is read from the page and a row is scrolled in before its texts are read.
Item {
    id: root

    width: 1000
    height: 300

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
            fakeFleet.reset();
            fakeFleet.nodes = ["alpha", "beta", "delta", "gamma"].map(name => fakeFleet.row(name, 300, {
                    failed_units: ["nginx.service"],
                    detail: "ssh: connect to host 192.0.2.12 port 22: Connection timed out"
                }));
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

        function test_expandAllOpensRowsOutsideTheView(): void {
            // Enough rows that the last one is far below the view with any font.
            fakeFleet.nodes = fakeFleet.nodes.concat(Array.from({
                length: 12
            }, (_, index) => fakeFleet.row("beta" + index, 300)));
            const page = opened();

            page.actions.find(each => each.objectName === "fleetExpandAll").trigger();

            verify(page.allExpanded);
            verify(["alpha", "beta", "delta", "gamma"].every(name => page.expanded[name] === true));
            tryVerify(() => rowOf(page, "gamma") === null, 3000, "the last row still exists although the first details fill the view");

            page.showRow("gamma");

            tryVerify(() => rowOf(page, "gamma") !== null);
            verify(findChild(rowOf(page, "gamma"), "nodeDetails").visible);
        }

        function test_collapseAllClosesRowsOutsideTheView(): void {
            const page = opened();
            const toggle = page.actions.find(each => each.objectName === "fleetExpandAll");
            toggle.trigger();
            page.showRow("gamma");

            toggle.trigger();

            verify(!page.allExpanded);
            verify(Object.keys(page.expanded).every(name => page.expanded[name] !== true));
            verify(!findChild(rowOf(page, "gamma"), "nodeDetails").visible);
        }

        name: "FleetExpand"
        when: windowShown
    }
}
