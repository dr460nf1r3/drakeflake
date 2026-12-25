import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    width: 900
    height: 700

    FakeModel {
        id: fakeGenerations

        property var cleanup_info: fakeGenerations.like("cleanup_info", {
            total: 100,
            free: 50,
            generations: 1,
            tried: 2
        })
        property bool cleanup_loading: false
        property var keepers: fakeGenerations.like("keepers", {
            rows: [],
            nh: true,
            error: ""
        })
        property bool keepers_loading: false
        property var calls: []

        function load_cleanup_info(): void {
            fakeGenerations.calls.push("info");
        }

        function load_keepers(again: bool): void {
            fakeGenerations.calls.push(again ? "keepers again" : "keepers");
        }

        function cleanup_preview(keep: int, days: int, shells: bool): var {
            return fakeGenerations.like("cleanup_preview", null);
        }

        function remove_tried(): void {
            fakeGenerations.calls.push("remove");
        }

        of: "GenerationsModel"
        helpers: ["calls"]
    }

    FakeApp {
        id: fakeApp

        generationsModel: fakeGenerations

        systemModel: FakeModel {
            property bool running: false
            property var capabilities: like("capabilities", {
                whole_system: true
            })

            of: "SystemModel"
        }
    }

    Component {
        id: pageComponent

        CleanupPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        property var page: null

        function init(): void {
            page = createTemporaryObject(pageComponent, root);
            verify(page !== null);
            fakeGenerations.calls = [];
        }

        function test_aVisitReadsWhatWasTriedMeanwhile(): void {
            page.visible = false;
            compare(fakeGenerations.calls, []);
            page.visible = true;
            compare(fakeGenerations.calls, ["info", "keepers"]);
        }

        function test_removedPackagesLeaveTheKeepersToo(): void {
            findChild(page, "cleanupTried").clicked();
            compare(fakeGenerations.calls, ["remove", "info", "keepers"]);
        }

        function test_oneGenerationIsNamedInTheSingular(): void {
            compare(findChild(page, "cleanupGenerations").text, "1 system generation");
        }

        function test_aHomeCleansOnlyWhatItsUserOwns(): void {
            verify(findChild(page, "cleanupKeepShells").visible);
            fakeApp.systemModel.capabilities = {
                whole_system: false
            };
            compare(findChild(page, "cleanupGenerations").text, "1 generation of your home");
            verify(!findChild(page, "cleanupKeepShells").visible);
            fakeApp.systemModel.capabilities = {
                whole_system: true
            };
        }

        name: "CleanupPage"
        when: windowShown
    }
}
