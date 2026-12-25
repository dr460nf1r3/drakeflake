import QtQuick
import QtTest

import "../src/qml/components"

Item {
    id: root

    width: 100
    height: 100

    Component {
        id: loadComponent

        Item {
            id: page

            property int loads: 0
            property alias content: content

            PageLoad {
                id: content

                owner: page

                onLoad: page.loads++
            }
        }
    }

    TestCase {
        function shown(): var {
            const page = createTemporaryObject(loadComponent, root);
            verify(page !== null);
            page.loads = 0;
            return page;
        }

        function test_aPageLoadsWhenItOpensAndWhenItComesBack(): void {
            const page = createTemporaryObject(loadComponent, root);
            compare(page.loads, 1);

            page.visible = false;
            compare(page.loads, 1);
            page.visible = true;
            compare(page.loads, 2);
        }

        function test_aPageAboutTheTargetWaitsForIt(): void {
            const page = shown();
            page.content.targetReady = false;
            page.visible = false;
            page.visible = true;
            wait(0);
            compare(page.loads, 0);

            page.content.targetReady = true;
            tryCompare(page, "loads", 1);
        }

        function test_theEndOfARunIsLoadedOnceThePageIsShown(): void {
            const page = shown();
            page.content.loaded = true;
            page.content.running = true;
            wait(0);
            compare(page.loads, 0);

            page.visible = false;
            page.content.running = false;
            wait(0);
            compare(page.loads, 0);

            page.visible = true;
            compare(page.loads, 1);
        }

        function test_whatIsHereStaysUntilItGetsStale(): void {
            const page = shown();
            page.content.loaded = true;
            page.visible = false;
            page.visible = true;
            page.content.targetReady = false;
            page.content.targetReady = true;
            wait(0);
            compare(page.loads, 0);

            page.content.basis = "beta";
            tryCompare(page, "loads", 1);
        }

        name: "PageLoad"
        when: windowShown
    }
}
