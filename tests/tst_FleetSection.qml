import QtQuick
import QtTest

import "../src/qml/pages/settings"

Item {
    id: root

    width: 900
    height: 600

    FakeModel {
        id: fakeFleet

        property var settings: fakeFleet.like("settings", {
            status_refresh: "app",
            status_minutes: 5,
            status_timeout: 10,
            health_timeout: 120,
            log_lines: 50,
            colmena_source: "path",
            deploy: {
                goal: "test",
                parallel: 4,
                nix_options: []
            }
        })
        property string lastRefresh: ""
        property string lastSource: ""
        property string lastNumber: ""
        property var lastDeploy: null
        property string lastAnywhere: ""
        property var lastBootstrap: null
        property var lastTray: []

        function set_status_refresh(name: string): string {
            fakeFleet.lastRefresh = name;
            return "";
        }

        function set_colmena_source(name: string): string {
            fakeFleet.lastSource = name;
            return "";
        }

        function deploy_rules(options: var, change: var): var {
            return fakeFleet.like("deploy_rules", {
                implied: {},
                keys_only: false
            });
        }

        function set_deploy_defaults(options: var): string {
            fakeFleet.lastDeploy = options;
            return options.goal === "boot" ? "These deploy options cannot be used" : "";
        }

        function set_nixos_anywhere_source(name: string): string {
            fakeFleet.lastAnywhere = name;
            return "";
        }

        function set_bootstrap_defaults(options: var): string {
            fakeFleet.lastBootstrap = options;
            return options.build_on === "remote" ? "These bootstrap options cannot be used" : "";
        }

        function set_tray_checks(folder: string, on: bool): string {
            fakeFleet.lastTray = [folder, on];
            return on && folder !== fakeFleet.settings.flake ? "Only the loaded hive can be checked by the tray." : "";
        }

        function set_fleet_number(name: string, value: int): string {
            fakeFleet.lastNumber = name + "=" + value;
            return value === 130 ? "status_timeout must be <b>between</b> 2 and 120, not 130" : "";
        }

        of: "FleetModel"
        helpers: ["lastRefresh", "lastSource", "lastNumber", "lastDeploy", "lastAnywhere", "lastBootstrap", "lastTray"]
    }

    Component {
        id: sectionComponent

        FleetSection {
            width: 800
            labelColumnWidth: 100
            fleetModel: fakeFleet
        }
    }

    TestCase {
        function init(): void {
            fakeFleet.settings = {
                status_refresh: "app",
                status_minutes: 5,
                status_timeout: 10,
                health_timeout: 120,
                log_lines: 50,
                colmena_source: "path",
                nixos_anywhere_source: "path",
                bootstrap: {
                    build_on: "local",
                    copy_host_keys: true
                },
                deploy: {
                    goal: "test",
                    parallel: 4,
                    nix_options: []
                }
            };
        }

        function test_showsTheSavedSettings(): void {
            const section = createTemporaryObject(sectionComponent, root);

            compare(findChild(section, "fleetRefresh").currentValue, "app");
            compare(findChild(section, "fleetColmenaSource").currentValue, "path");
            compare(findChild(section, "fleetMinutes").displayText, "every 5 minutes");
            compare(findChild(section, "fleetTimeout").displayText, "10 seconds");
            compare(findChild(section, "fleetHealthTimeout").displayText, "120 seconds");
        }

        function test_theHealthWaitReachesTheModel(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const box = findChild(section, "fleetHealthTimeout");

            box.value = 300;
            box.valueModified();
            compare(fakeFleet.lastNumber, "health_timeout=300");
        }

        function test_theLogLinesReachTheModel(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const box = findChild(section, "fleetLogLines");

            compare(box.displayText, "50 lines");
            box.value = 200;
            box.valueModified();
            compare(fakeFleet.lastNumber, "log_lines=200");
        }

        function test_choicesReachTheModel(): void {
            const section = createTemporaryObject(sectionComponent, root);

            findChild(section, "fleetRefresh").picked("page");
            compare(fakeFleet.lastRefresh, "page");
            findChild(section, "fleetColmenaSource").picked("flake_input");
            compare(fakeFleet.lastSource, "flake_input");
            section.setNumber("status_minutes", 15);
            compare(fakeFleet.lastNumber, "status_minutes=15");
        }

        function test_aRefusedNumberShowsPlainText(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const error = findChild(section, "fleetSettingError");

            verify(!error.visible);
            section.setNumber("status_timeout", 130);
            verify(error.visible);
            compare(error.problem, "status_timeout must be <b>between</b> 2 and 120, not 130");
        }

        function test_minutesNeedARefresh(): void {
            fakeFleet.settings = {
                status_refresh: "off",
                status_minutes: 1,
                status_timeout: 10,
                health_timeout: 120,
                log_lines: 50,
                colmena_source: "path"
            };
            const section = createTemporaryObject(sectionComponent, root);

            verify(!findChild(section, "fleetMinutes").enabled);
            compare(findChild(section, "fleetMinutes").displayText, "every minute");
        }

        function test_deployDefaultsReachTheModel(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const error = findChild(section, "fleetDeployError");
            fakeFleet.lastDeploy = null;

            compare(findChild(section, "deployGoal").currentValue, "test");
            findChild(section, "deployGoal").picked("dry_activate");
            compare(fakeFleet.lastDeploy.goal, "dry_activate");
            compare(fakeFleet.lastDeploy.parallel, 4);
            verify(!error.visible);

            findChild(section, "deployNixAdd").clicked();
            compare(fakeFleet.lastDeploy.nix_options, []);

            findChild(section, "deployGoal").picked("boot");
            verify(error.visible);
        }

        function test_installDefaultsAndTheSourceReachTheModel(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const error = findChild(section, "fleetBootstrapError");
            fakeFleet.lastBootstrap = null;

            compare(findChild(section, "fleetAnywhereSource").currentValue, "path");
            findChild(section, "fleetAnywhereSource").picked("flake_input");
            compare(fakeFleet.lastAnywhere, "flake_input");

            const debug = findChild(section, "bootstrap_debug");
            debug.checked = true;
            debug.toggled();
            compare(fakeFleet.lastBootstrap.debug, true);
            compare(fakeFleet.lastBootstrap.build_on, "local");
            verify(!error.visible);

            findChild(section, "bootstrapBuildOn").picked("remote");
            verify(error.visible);
        }

        function test_trayChecksNeedALoadedHive(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const box = findChild(section, "fleetTrayChecks");

            verify(!box.enabled);
            verify(!box.checked);
            compare(findChild(section, "fleetTrayChecksHint").text, "Read a hive on the Fleet page to turn this on.");
        }

        function test_trayChecksOfTheLoadedHiveReachTheModel(): void {
            fakeFleet.settings = Object.assign({}, fakeFleet.settings, {
                status_refresh: "app_tray",
                flake: "/flakes/alpha",
                tray_checks: ["/flakes/alpha", "/flakes/my beta"]
            });
            fakeFleet.lastTray = [];
            const section = createTemporaryObject(sectionComponent, root);
            const box = findChild(section, "fleetTrayChecks");

            verify(box.enabled);
            verify(box.checked);
            box.checked = false;
            box.toggled();
            compare(fakeFleet.lastTray, ["/flakes/alpha", false]);

            compare(findChild(section, "fleetTrayFolder_0").text, "/flakes/my beta");
            verify(!findChild(section, "fleetTrayFolder_1"));
            findChild(section, "fleetTrayRemove_0").clicked();
            compare(fakeFleet.lastTray, ["/flakes/my beta", false]);
            verify(!findChild(section, "fleetTrayChecksError").visible);
        }

        function test_aRefusedTrayCheckShowsWhy(): void {
            fakeFleet.settings = Object.assign({}, fakeFleet.settings, {
                status_refresh: "app",
                flake: "/flakes/alpha",
                tray_checks: []
            });
            const section = createTemporaryObject(sectionComponent, root);
            const checks = findChild(section, "fleetTrayChecks").parent;

            compare(findChild(section, "fleetTrayChecksHint").text, "The tray checks only while status checks are set to run while DrakeFlake or the tray runs.");
            checks.store("/flakes/gamma", true);
            const error = findChild(section, "fleetTrayChecksError");
            verify(error.visible);
        }

        name: "FleetSection"
        when: windowShown
    }
}
