.pragma library
.import "fleet.js" as Fleet
.import "fleetshots.js" as Shots

// Runs last in the hive suite. nixos-anywhere is the fixture's stub (DRAKEFLAKE_NIXOS_ANYWHERE),
// which records its arguments, writes the hardware report and never reaches a host or a disk.
// The hive has four nodes, so every row is in view.

function sheet(test) {
    return Fleet.page(test).bootstrapSheet;
}

function inSheet(test, objectName) {
    return test.findChild(sheet(test).contentItem, objectName);
}

function command(test) {
    const field = inSheet(test, "bootstrapCommand");
    return field ? field.text : "";
}

function install(test) {
    return sheet(test).customFooterActions.find(action => action.objectName === "bootstrapInstall");
}

function type(test, text) {
    inSheet(test, "bootstrapTyped").text = text;
}

function hardwareIn(test) {
    return (sheet(test).start.flake || "") + "/hosts/alpha/facter.json";
}

function sheetSteps(test) {
    return [
        {
            name: "fleet bootstrap only for nodes with disks",
            timeout: 10000,
            until: () => ["alpha", "beta", "delta", "gamma"].every(name => Fleet.row(test, name) !== null),
            then: () => {
                test.check(Fleet.visible(test, "alpha", "nodeBootstrap"), "alpha offers no install");
                test.check(!Fleet.visible(test, "beta", "nodeBootstrap"), "beta without disks offers an install");
                test.check(!Fleet.visible(test, "gamma", "nodeBootstrap"), "gamma without disks offers an install");
                test.check(!Fleet.visible(test, "delta", "nodeBootstrap"), "broken delta offers an install");
                test.check(Fleet.visible(test, "alpha", "nodeRollback"), "alpha has no roll back record before the install");
                test.check(Fleet.text(test, "alpha", "nodeHealth") === "healthy after the deploy", "alpha health before the install " + Fleet.text(test, "alpha", "nodeHealth"));
            }
        },
        {
            name: "fleet bootstrap sheet",
            run: () => test.findChild(Fleet.row(test, "alpha"), "nodeBootstrap").clicked(),
            timeout: 10000,
            until: () => sheet(test).opened && command(test).length > 0,
            then: () => {
                test.check(!install(test).enabled, "Install is enabled before the name is typed");
                test.check(inSheet(test, "bootstrapWipes").visible, "the sheet does not warn about the disks");
                test.check(inSheet(test, "bootstrapWipes").text.indexOf("All data on them is destroyed: /dev/vda") >= 0, "the warning does not name /dev/vda " + inSheet(test, "bootstrapWipes").text);
                test.check(inSheet(test, "bootstrapWipes").height > 0, "the warning has no height");
                test.check(inSheet(test, "bootstrapHost").text === "192.0.2.11", "host " + inSheet(test, "bootstrapHost").text);
                test.check(command(test) === "nixos-anywhere --copy-host-keys --flake '.#alpha' --target-host root@192.0.2.11", "command " + command(test));
            },
            delay: 300
        },
        Shots.withMessage(test, "fleet-bootstrap-sheet", () => inSheet(test, "bootstrapWipes")),
        {
            name: "fleet bootstrap through a forwarded port",
            run: () => {
                test.check(!inSheet(test, "bootstrapForwarded").visible, "port 22 asks about a forwarded port");
                test.check(install(test).text === "Erase Disks and Install", "the button says " + install(test).text);
                sheet(test).setTarget("port", 2222);
                inSheet(test, "bootstrapForwarded").checked = true;
                inSheet(test, "bootstrapForwarded").toggled();
            },
            timeout: 10000,
            until: () => command(test).includes("--post-kexec-ssh-port 2222"),
            then: () => {
                test.check(inSheet(test, "bootstrapForwarded").visible, "another port does not ask");
                test.shot("fleet-bootstrap-forwarded");
            },
            delay: 400
        },
        {
            name: "fleet bootstrap at port 22 again",
            run: () => sheet(test).setTarget("port", 22),
            timeout: 10000,
            until: () => !command(test).includes("--post-kexec-ssh-port") && !inSheet(test, "bootstrapForwarded").visible
        },
        {
            name: "fleet bootstrap refuses a hardware config outside the flake",
            run: () => {
                inSheet(test, "bootstrapHardware").picked("nixos_facter");
                inSheet(test, "bootstrapHardwarePath").textEdited("/srv/facter.json");
                type(test, "alpha");
            },
            timeout: 10000,
            until: () => inSheet(test, "bootstrapProblem").visible,
            then: () => {
                test.check(command(test) === "", "a command for a path outside the flake " + command(test));
                test.check(!install(test).enabled, "Install is enabled for a path outside the flake");
                test.shot("fleet-bootstrap-outside");
            },
            delay: 300
        },
        {
            name: "fleet bootstrap waits for the node name",
            run: () => {
                inSheet(test, "bootstrapHardwarePath").textEdited(hardwareIn(test));
                type(test, "alph");
            },
            timeout: 10000,
            until: () => command(test).indexOf("--generate-hardware-config nixos-facter") >= 0,
            then: () => {
                test.check(!install(test).enabled, "Install is enabled for a wrong name");
                type(test, "alpha");
                test.check(install(test).enabled, "Install stays disabled for the right name");
                test.shot("fleet-bootstrap-confirm");
            },
            delay: 300
        }
    ];
}

function runSteps(test) {
    const fleet = () => test.app.fleetModel;
    const shown = () => fleet().bootstrap || ({});

    return [
        {
            name: "fleet bootstrap runs nixos-anywhere",
            run: () => install(test).trigger(),
            timeout: 60000,
            until: () => sheet(test).refusal !== "" || (shown().running === false && (shown().result || "") !== ""),
            then: () => {
                const log = test.app.consoleModel.log_text();
                test.check(sheet(test).refusal === "", "the install was refused: " + sheet(test).refusal);
                test.check(shown().result === "succeeded", "bootstrap " + shown().result);
                test.check(shown().hardware === hardwareIn(test), "hardware " + shown().hardware);
                test.check(log.indexOf("--generate-hardware-config nixos-facter " + hardwareIn(test) + " --copy-host-keys --flake '.#alpha' --target-host root@192.0.2.11") >= 0, "the Console has no nixos-anywhere argv");
                test.check(log.indexOf("### Installing NixOS ###") >= 0, "the Console has no output of the stub");
                test.check(test.findChild(Fleet.page(test), "fleetBootstrapResult").visible, "the page shows no install result");
                test.check(!test.findChild(Fleet.page(test), "fleetPlaceholder").visible, "the page says there is no hive");
                test.check(Fleet.row(test, "alpha") !== null, "the rows are gone while the flake is read again");
            },
            delay: 300
        },
        Shots.withBanner(test, "fleet-bootstrapped", "fleetBootstrapResult"),
        {
            // The new hardware config reloads the flake, which reads the hive again.
            name: "fleet bootstrap rows are back after the reload",
            timeout: 120000,
            until: () => !fleet().loading && Fleet.visible(test, "alpha", "nodeBootstrap"),
            then: () => {
                test.check(shown().result === "succeeded", "the reload lost the install result " + shown().result);
                test.check(test.findChild(Fleet.page(test), "fleetBootstrapResult").visible, "the reload hid the install result");
                test.check(!Fleet.visible(test, "alpha", "nodeRollback"), "the install kept the roll back record");
                test.check(!Fleet.visible(test, "alpha", "nodeHealth"), "the install kept the health mark " + Fleet.text(test, "alpha", "nodeHealth"));
            },
            delay: 300
        },
        Shots.withBanner(test, "fleet-bootstrap-reloaded", "fleetBootstrapResult"),
        {
            name: "fleet bootstrap remembers the hardware config",
            run: () => test.findChild(Fleet.row(test, "alpha"), "nodeBootstrap").clicked(),
            timeout: 30000,
            until: () => sheet(test).opened && command(test).length > 0,
            then: () => {
                test.check(inSheet(test, "bootstrapHardware").currentValue === "nixos_facter", "hardware choice " + inSheet(test, "bootstrapHardware").currentValue);
                test.check(inSheet(test, "bootstrapTyped").text === "", "the typed name survived");
                test.check(!install(test).enabled, "Install is enabled in a new sheet");
            },
            delay: 300
        },
        Shots.withMessage(test, "fleet-bootstrap-remembered", () => inSheet(test, "bootstrapWipes")),
        {
            name: "fleet bootstrap sheet closed",
            run: () => sheet(test).close(),
            timeout: 10000,
            until: () => !sheet(test).visible
        }
    ];
}

// The tray itself does not run in the self-test. These steps check that the switch saves the folder.
function traySteps(test) {
    const settings = () => test.app.sectionPages.settings;
    const box = () => test.findChild(settings(), "fleetTrayChecks");
    const saved = () => test.app.fleetModel.settings.tray_checks || [];
    const flake = () => test.app.fleetModel.settings.flake || "";

    return [
        {
            name: "fleet tray checks switch",
            run: () => test.app.showSettings("integrations"),
            timeout: 10000,
            until: () => box() !== null && box().height > 0,
            then: () => {
                test.check(box() !== null && box().enabled, "the tray checks switch is disabled with a hive loaded");
                test.check(!box().checked, "tray checks are on before anyone asked");
                box().checked = true;
                box().toggled();
                test.check(saved().indexOf(flake()) >= 0, "the hive was not saved for the tray: " + saved().join(", "));
            },
            delay: 800
        },
        {
            name: "screenshot fleet-tray-checks",
            run: () => {
                const view = settings().flickable;
                const top = box().mapToItem(view.contentItem, 0, 0).y;
                view.contentY = Math.max(0, Math.min(top - view.height / 2, view.contentHeight - view.height));
            },
            timeout: 10000,
            until: () => {
                const view = settings().flickable;
                const top = box().mapToItem(view, 0, 0).y;
                return top >= 0 && top + box().height <= view.height;
            },
            then: () => test.shot("fleet-tray-checks"),
            delay: 300
        },
        {
            name: "fleet tray checks off again",
            run: () => {
                box().checked = false;
                box().toggled();
            },
            then: () => {
                test.check(saved().length === 0, "the hive stayed saved for the tray: " + saved().join(", "));
                test.check(test.findChild(settings(), "fleetTrayChecksError").visible === false, "turning tray checks off showed an error");
            }
        }
    ];
}

function steps(test) {
    return sheetSteps(test).concat(runSteps(test), traySteps(test));
}
