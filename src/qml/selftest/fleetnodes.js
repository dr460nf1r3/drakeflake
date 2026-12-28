.pragma library
.import "fleet.js" as Fleet

// Runs after the steps of fleet.js. alpha builds here with a test deploy, beta builds on the node
// and fails there, so one deploy runs colmena twice.
const ALPHA_RUN = " apply --verbose --no-build-on-target --on alpha test";
const BETA_RUN = " apply --verbose --build-on-target --on beta switch";

// The login Open terminal runs for beta, from its hive values only.
const BETA_SSH = "'ssh' '-l' 'deploy' '-p' '2222' '--' '192.0.2.12'; ";

function inSheet(test, objectName) {
    return Fleet.inSheet(test, objectName);
}

function visible(test, objectName) {
    const found = inSheet(test, objectName);
    return found !== null && found.visible;
}

function detailsOpen(test, name) {
    const details = test.findChild(Fleet.row(test, name), "nodeDetails");
    return details !== null && details.visible;
}

// A row opens its details below itself. One toolbar button opens or closes every row.
function detailSteps(test) {
    const names = () => Fleet.page(test).shown.map(node => node.name);
    const fleet = () => test.app.fleetModel;
    const expanded = name => Fleet.page(test).expanded[name] === true;

    return [
        {
            name: "fleet select out of sync",
            run: () => Fleet.trigger(test, "fleetSelectPending"),
            then: () => {
                const selected = Fleet.page(test).selected;
                test.check(selected.join() === "alpha", "selected " + selected.join());
                const pending = Fleet.text(test, "alpha", "nodePending");
                test.check(pending === "2 commits behind the flake. They change this node.", "alpha pending " + pending);
            },
            delay: 300
        },
        {
            name: "screenshot fleet-select-pending",
            then: () => test.shot("fleet-select-pending"),
            delay: 300
        },
        {
            name: "fleet selection cleared",
            then: () => Fleet.page(test).selected = []
        },
        {
            name: "fleet row details",
            run: () => Fleet.row(test, "alpha").toggleRequested("alpha"),
            timeout: 10000,
            until: () => detailsOpen(test, "alpha"),
            then: () => {
                test.check(!detailsOpen(test, "beta"), "opening alpha opened beta");
                test.check(Fleet.visible(test, "alpha", "nodeFailedUnits"), "alpha details show no failed units");
                for (const value of ["state", "kernel", "uptime", "disk"])
                    test.check(Fleet.visible(test, "alpha", "nodeValue_" + value), "alpha details show no " + value);
                test.shot("fleet-row-details");
            },
            delay: 300
        },
        {
            // The stub prints recorded journal lines for alpha's nginx.service.
            name: "fleet unit log",
            run: () => test.findChild(Fleet.row(test, "alpha"), "nodeShowLog_nginx.service").clicked(),
            timeout: 30000,
            until: () => fleet().log.unit === "nginx.service" && fleet().log.running === false,
            then: () => {
                const log = fleet().log;
                test.check(log.error === "", "the log read failed " + log.error + " " + log.message);
                test.check(log.text.startsWith("2026-12-21T09:58:02+0000 alpha systemd[1]: Starting"), "log text " + log.text.slice(0, 80));
                test.check(log.text.indexOf("Succeeded") < 0, "the log keeps colmena's end line");
                test.check(Fleet.visible(test, "alpha", "nodeLog"), "alpha details show no log");
                test.shot("fleet-unit-log");
            },
            delay: 300
        },
        {
            name: "fleet open terminal",
            run: () => {
                Fleet.page(test).toggleDetails("beta");
                Fleet.page(test).showRow("beta");
            },
            timeout: 10000,
            until: () => detailsOpen(test, "beta") && Fleet.visible(test, "beta", "nodeRowTerminal"),
            then: () => {
                test.check(test.findChild(Fleet.row(test, "beta"), "nodeOpenTerminal") === null, "the details still hold an Open terminal button");
                test.findChild(Fleet.row(test, "beta"), "nodeRowTerminal").clicked();
                const terminal = fleet().terminal;
                test.check(terminal.node === "beta" && terminal.error === "", "terminal refused " + terminal.error);
                test.check(terminal.command.startsWith(BETA_SSH), "terminal command " + terminal.command);
                test.check(!Fleet.visible(test, "beta", "nodeRemoteRefusal"), "beta shows a refusal");
                test.check(fleet().open_terminal("gamma") !== "", "gamma has no target host and still got a terminal");
            }
        },
        // Open details can be taller than the page, and the table creates no row below the view.
        // The open state is read from the page, and a row is scrolled in before its texts are read.
        {
            name: "fleet expand all",
            run: () => Fleet.trigger(test, "fleetExpandAll"),
            timeout: 10000,
            until: () => names().every(name => expanded(name)),
            then: () => test.shot("fleet-expanded-all"),
            delay: 300
        },
        {
            name: "fleet expanded beta",
            run: () => Fleet.page(test).showRow("beta"),
            timeout: 10000,
            until: () => detailsOpen(test, "beta"),
            then: () => test.check(Fleet.visible(test, "beta", "nodeDetail"), "beta details show no ssh error")
        },
        {
            name: "fleet expanded delta",
            run: () => Fleet.page(test).showRow("delta"),
            timeout: 10000,
            until: () => detailsOpen(test, "delta"),
            then: () => test.check(Fleet.visible(test, "delta", "nodeError"), "delta details show no error")
        },
        {
            name: "fleet collapse all",
            run: () => Fleet.trigger(test, "fleetExpandAll"),
            timeout: 10000,
            until: () => names().every(name => !expanded(name)),
            then: () => {
                test.check(Fleet.page(test).allExpanded === false, "the page still counts every row as open");
                Fleet.page(test).showRow(names()[0]);
            }
        }
    ];
}

// Kept rows stay in view while the hive is read again, so their buttons wait for the new list.
function readAgainSteps(test) {
    const fleet = () => test.app.fleetModel;
    const check = () => test.findChild(Fleet.row(test, "alpha"), "nodeCheck");

    return [
        {
            name: "fleet row buttons wait while the hive is read again",
            run: () => {
                Fleet.trigger(test, "fleetReload");
                test.check(fleet().loading, "reading again did not start");
                test.check(!check().enabled, "the check of a kept row is enabled while the hive is read");
                const refused = fleet().roll_back("alpha", "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-test");
                test.check(refused.startsWith("The hive is being read"), "a roll back was not refused while the hive is read: " + refused);
                test.shot("fleet-reading-again");
            },
            timeout: 600000,
            until: () => !fleet().loading,
            then: () => test.check(check().enabled, "the check stayed disabled after the hive was read")
        }
    ];
}

// A flake without a colmenaHive output never shows the page.
function hidden(test) {
    return [
        {
            name: "fleet hidden without a hive",
            run: () => test.app.showSection("overview"),
            delay: 300,
            then: () => {
                test.check(!test.app.fleetModel.available, "testflake counts as a hive: " + test.app.fleetModel.message);
                test.check(!test.app.globalDrawer.leaf("fleet").visible, "Fleet entry shown for a flake without a hive");
            }
        }
    ];
}

function steps(test) {
    const fleet = () => test.app.fleetModel;
    const sheet = () => Fleet.sheet(test);
    const ended = () => sheet().refusal !== "" || (!fleet().deploying && fleet().deploy_result !== "" && !fleet().comparing);

    return readAgainSteps(test).concat(detailSteps(test), [
        {
            name: "fleet deploy sheet with options per node",
            run: () => {
                Fleet.select(test, "alpha", true);
                Fleet.select(test, "beta", true);
                Fleet.trigger(test, "fleetDeploy");
            },
            timeout: 10000,
            until: () => sheet().opened && inSheet(test, "deployChange_alpha") !== null,
            then: () => {
                inSheet(test, "deployChange_alpha").clicked();
                inSheet(test, "deployBuildOn_alpha").picked("never");
                inSheet(test, "deployGoal_alpha").picked("test");
                inSheet(test, "deployChange_beta").clicked();
                inSheet(test, "deployBuildOn_beta").picked("always");
                const lines = Fleet.command(test).split("\n");
                test.check(lines.length === 2, "two runs " + Fleet.command(test));
                test.check(lines[0].endsWith(ALPHA_RUN), "first run " + lines[0]);
                test.check(lines[1].endsWith(BETA_RUN), "second run " + lines[1]);
                test.check(visible(test, "deployOwn_alpha") && visible(test, "deployOwn_beta"), "a node with its own options has no mark");
                test.check(visible(test, "deployRuns"), "the sheet does not say how many runs start");
                test.shot("fleet-deploy-per-node");
            },
            delay: 300
        },
        {
            name: "fleet deploy runs colmena once per set of options",
            run: () => Fleet.confirm(test),
            timeout: 60000,
            until: ended,
            then: () => {
                const log = test.app.consoleModel.log_text();
                test.check(fleet().deploy_result === "failed", "two run deploy " + fleet().deploy_result);
                test.check(log.indexOf(ALPHA_RUN) >= 0, "the Console has no line for the run of alpha");
                test.check(log.indexOf(BETA_RUN) >= 0, "the Console has no line for the run of beta");
                test.check(log.indexOf(ALPHA_RUN) < log.indexOf(BETA_RUN), "the run that builds here did not start first");
                test.check(Fleet.text(test, "alpha", "nodeDeploy") === "deployed", "alpha progress " + Fleet.text(test, "alpha", "nodeDeploy"));
                test.check(Fleet.text(test, "beta", "nodeDeploy") === "deploy failed", "beta progress " + Fleet.text(test, "beta", "nodeDeploy"));
            }
        },
        {
            name: "fleet deploy sheet remembers the node options",
            run: () => Fleet.trigger(test, "fleetDeploy"),
            timeout: 10000,
            until: () => sheet().opened && inSheet(test, "deployOwn_alpha") !== null,
            then: () => {
                test.check(visible(test, "deployOwn_alpha"), "alpha lost its own options");
                test.check(inSheet(test, "deploySummary_alpha").text === "test · built here", "alpha summary " + inSheet(test, "deploySummary_alpha").text);
                inSheet(test, "deployReset_alpha").clicked();
                inSheet(test, "deployReset_beta").clicked();
                test.check(!visible(test, "deployOwn_alpha"), "alpha keeps its mark after a reset");
                test.check(Fleet.command(test).split("\n").length === 1, "a reset still runs twice " + Fleet.command(test));
                sheet().close();
            },
            delay: 300
        },
        {
            // The sheet is still open while it fades out, so the next step waits for it to go.
            name: "fleet deploy sheet closed",
            timeout: 10000,
            until: () => !sheet().visible,
            then: () => test.check(!fleet().deploying, "closing the sheet started a deploy")
        },
        {
            name: "fleet deploy sheet after a reset",
            run: () => Fleet.trigger(test, "fleetDeploy"),
            timeout: 10000,
            until: () => sheet().opened && inSheet(test, "deployOwn_alpha") !== null,
            then: () => {
                test.check(!visible(test, "deployOwn_alpha") && !visible(test, "deployOwn_beta"), "the reset was not remembered");
                sheet().close();
            },
            delay: 300
        }
    ]);
}
