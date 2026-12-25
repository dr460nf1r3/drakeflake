import QtQuick
import QtTest

import "../src/qml/main"

Item {
    id: root

    width: 100
    height: 100

    FakeModel {
        id: fleet

        property bool available: true
        property bool loading: false
        property string problem: ""
        property var nodes: fleet.like("nodes", [
            {
                name: "alpha"
            }
        ])
        property bool checking: false
        property bool due: true
        property int checks: 0
        property var settings: ({
                status_refresh: "app",
                status_minutes: 5
            })
        property int compares: 0

        function check_due(): bool {
            return fleet.due;
        }

        function check_all(): string {
            fleet.checks += 1;
            fleet.nodes = fleet.nodes.slice();
            return "";
        }

        function compare(): string {
            fleet.compares += 1;
            return "";
        }

        of: "FleetModel"
        helpers: ["due", "checks", "compares"]
    }

    Component {
        id: refreshComponent

        FleetRefresh {
        }
    }

    TestCase {
        function init(): void {
            failOnWarning(/Binding loop/);
        }

        function make(mode: string, pageOpen: bool, extra: var): var {
            Object.assign(fleet, {
                loading: false,
                problem: "",
                checking: false,
                due: true,
                settings: {
                    status_refresh: mode,
                    status_minutes: 5
                },
                checks: 0,
                compares: 0
            }, extra || {});
            const refresh = createTemporaryObject(refreshComponent, root, {
                fleet: fleet,
                pageOpen: pageOpen
            });
            return {
                fleet: fleet,
                refresh: refresh
            };
        }

        function test_appChecksOnceTheListIsReady(): void {
            const made = make("app", false, {
                loading: true
            });
            compare(made.fleet.checks, 0);
            verify(!made.refresh.active);

            made.fleet.loading = false;
            tryCompare(made.fleet, "checks", 1);
            verify(made.refresh.active);
        }

        // A comparison can build derivations, so only the button starts one.
        function test_refreshNeverCompares(): void {
            const made = make("app", true);
            made.refresh.checkIfDue();
            made.fleet.checking = true;
            made.fleet.checking = false;

            verify(made.fleet.checks > 0);
            compare(made.fleet.compares, 0);
        }

        function test_aRecentCheckIsNotRepeated(): void {
            const made = make("app", false, {
                due: false
            });

            verify(made.refresh.active);
            compare(made.fleet.checks, 0);
        }

        function test_pageModeWaitsForThePage(): void {
            const made = make("page", false);
            verify(!made.refresh.active);
            compare(made.fleet.checks, 0);

            made.refresh.pageOpen = true;
            verify(made.refresh.active);
            tryCompare(made.fleet, "checks", 1);
        }

        function test_offNeverChecks(): void {
            const made = make("off", true);

            verify(!made.refresh.active);
            compare(made.fleet.checks, 0);
        }

        function test_aFailedListStopsTheTimer(): void {
            const made = make("app_tray", false);
            verify(made.refresh.active);

            made.fleet.problem = "missing";
            verify(!made.refresh.active);
        }

        function test_noModelNoTimer(): void {
            const refresh = createTemporaryObject(refreshComponent, root, {
                fleet: null,
                pageOpen: true
            });

            verify(!refresh.active);
        }

        function test_intervalFollowsTheSetting(): void {
            const made = make("app", false);
            compare(made.refresh.interval, 5 * 60000);

            made.fleet.settings = {
                status_refresh: "app",
                status_minutes: 15
            };
            compare(made.refresh.interval, 15 * 60000);
        }

        name: "FleetRefresh"
    }
}
