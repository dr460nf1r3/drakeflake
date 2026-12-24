import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    width: 1400
    height: 400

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
        function init(): void {
            failOnWarning(/TypeError|Binding loop/);
            fakeFleet.reset();
            fakeFleet.nodes = rows(40, 300);
        }

        // The model sends a new array with each of its messages.
        function rows(count: int, uptime: int): var {
            return Array.from({
                length: count
            }, (_, at) => fakeFleet.row("node" + String(at).padStart(2, "0"), uptime));
        }

        function opened(): var {
            const page = createTemporaryObject(pageComponent, root);
            waitForRendering(page);
            return page;
        }

        function placeOf(page: var, name: string): real {
            return findChild(page, "fleetRow_" + name).mapToItem(page, 0, 0).y;
        }

        function test_aMessageOfTheModelKeepsThePlaceAndTheFocus(): void {
            const page = opened();
            page.showRow("node20");
            waitForRendering(page);
            const row = findChild(page, "fleetRow_node20");
            const place = placeOf(page, "node20");
            const button = findChild(row, "nodeRowTerminal");
            button.forceActiveFocus();

            fakeFleet.nodes = rows(40, 400);
            waitForRendering(page);

            compare(findChild(page, "fleetRow_node20"), row);
            compare(placeOf(page, "node20"), place);
            verify(button.activeFocus);
        }

        function test_aNewNodeKeepsThePlace(): void {
            const page = opened();
            page.toggleDetails("node20");
            page.showRow("node20");
            findChild(page, "fleetTable").contentY += 10;
            waitForRendering(page);
            const place = placeOf(page, "node20");

            fakeFleet.nodes = rows(41, 300);
            waitForRendering(page);

            compare(placeOf(page, "node20"), place);
            compare(findChild(page, "fleetTable").count, 41);
        }

        function test_fewerNodesLeaveNoEmptyTable(): void {
            const page = opened();
            page.showRow("node39");
            waitForRendering(page);

            fakeFleet.nodes = rows(3, 300);
            waitForRendering(page);

            const place = placeOf(page, "node00");
            verify(place > 0 && place < page.height, "the first row is at " + place);
        }

        function test_aNewCheckTakesTheOldRefusalAway(): void {
            const page = opened();
            const banner = findChild(page, "fleetStatusProblem");
            fakeFleet.refusal = "colmena is missing";
            findChild(findChild(page, "fleetRow_node00"), "nodeCheck").clicked();
            compare(banner.text, "<span>colmena is missing</span>");

            fakeFleet.checking = true;
            fakeFleet.status_message = "colmena exited with code 1";
            fakeFleet.checking = false;

            compare(banner.text, "<span>colmena exited with code 1</span>");
        }

        name: "FleetPlace"
        when: windowShown
    }
}
