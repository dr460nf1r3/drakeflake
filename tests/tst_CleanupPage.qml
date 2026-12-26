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
            property var cleanups: []
            property var capabilities: like("capabilities", {
                whole_system: true
            })

            function clean_up(keep: int, days: int, shells: bool, optimise: bool): void {
                cleanups = cleanups.concat([[keep, days, shells, optimise]]);
            }

            of: "SystemModel"
            helpers: ["cleanups"]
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
            fakeApp.systemModel.cleanups = [];
        }

        function test_nothingRunsBeforeTheDialogIsConfirmed_data(): var {
            return [
                {
                    tag: "with nh",
                    nh: true
                },
                {
                    tag: "without nh",
                    nh: false
                }
            ];
        }

        function test_nothingRunsBeforeTheDialogIsConfirmed(data: var): void {
            const button = name => page.previewSheet.customFooterActions.find(action => action.objectName === name);
            const keepers = fakeGenerations.keepers;
            fakeGenerations.keepers = Object.assign({}, keepers, {
                nh: data.nh
            });

            mouseClick(findChild(page, "cleanupStart"));
            tryCompare(page.previewSheet, "opened", true);
            compare(fakeApp.systemModel.cleanups, []);

            keyClick(Qt.Key_Return);
            compare(fakeApp.systemModel.cleanups, []);

            button("cleanupCancel").trigger();
            tryCompare(page.previewSheet, "visible", false);
            compare(fakeApp.systemModel.cleanups, []);

            mouseClick(findChild(page, "cleanupStart"));
            tryCompare(page.previewSheet, "opened", true);
            fakeGenerations.keepers_loading = true;
            verify(!button("cleanupConfirm").enabled);
            fakeGenerations.keepers_loading = false;
            button("cleanupConfirm").trigger();
            compare(fakeApp.systemModel.cleanups, [[5, 7, false, false]]);
            fakeGenerations.keepers = keepers;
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
