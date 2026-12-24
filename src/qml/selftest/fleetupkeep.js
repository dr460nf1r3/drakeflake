.pragma library
.import "fleet.js" as Fleet
.import "fleetshots.js" as Shots

// Runs after the deploys. The stub frees space on alpha and gives it another boot, beta is offline.

function sheet(test) {
    return Fleet.page(test).upkeepSheet;
}

function menu(test, objectName) {
    const parent = Fleet.page(test).actions.find(action => action.objectName === "fleetMaintenance");
    return parent.children.find(action => action.objectName === objectName);
}

function steps(test) {
    const fleet = () => test.app.fleetModel;
    const ended = () => fleet().upkeep.running === false && fleet().upkeep.result.length > 0;

    return [
        {
            name: "fleet garbage collection sheet",
            run: () => {
                Fleet.page(test).selected = [];
                menu(test, "fleetCollect").trigger();
            },
            timeout: 10000,
            until: () => sheet(test).opened,
            then: () => {
                test.check(sheet(test).nodes.join() === "alpha,beta", "collects on " + sheet(test).nodes.join());
                test.check(test.findChild(sheet(test).contentItem, "upkeepKeepDays").value === 30, "the sheet does not keep 30 days");
                test.shot("fleet-collect-sheet");
            },
            delay: 300
        },
        {
            // beta does not answer, so only alpha's row names the space.
            name: "fleet garbage collection",
            run: () => sheet(test).confirm(),
            timeout: 60000,
            until: ended,
            then: () => {
                test.check(fleet().upkeep.result === "failed", "collection " + fleet().upkeep.result);
                test.check(Fleet.text(test, "alpha", "nodeUpkeep") === "freed 812.40 MiB", "alpha " + Fleet.text(test, "alpha", "nodeUpkeep"));
                test.check(Fleet.text(test, "beta", "nodeUpkeep") === "collection failed", "beta " + Fleet.text(test, "beta", "nodeUpkeep"));
                test.check(Fleet.text(test, "beta", "nodeUpkeepError").indexOf("timed out") >= 0, "beta error " + Fleet.text(test, "beta", "nodeUpkeepError"));
            }
        },
        Shots.withBanner(test, "fleet-collected", "fleetUpkeepResult"),
        {
            // Without a checked box the sheet picks the nodes that need a restart.
            name: "fleet restart sheet",
            run: () => menu(test, "fleetRestart").trigger(),
            timeout: 10000,
            until: () => sheet(test).opened,
            then: () => test.check(sheet(test).nodes.join() === "alpha", "restarts " + sheet(test).nodes.join()),
            delay: 500
        },
        {
            name: "screenshot fleet-restart-sheet",
            then: () => test.shot("fleet-restart-sheet"),
            delay: 300
        },
        {
            name: "fleet restart waits for the node",
            run: () => sheet(test).confirm(),
            timeout: 90000,
            until: ended,
            then: () => {
                test.check(fleet().upkeep.result === "succeeded", "restart " + fleet().upkeep.result + ", " + Fleet.text(test, "alpha", "nodeUpkeepError"));
                test.check(Fleet.text(test, "alpha", "nodeUpkeep") === "restarted", "alpha " + Fleet.text(test, "alpha", "nodeUpkeep"));
                test.check(Fleet.text(test, "alpha", "nodeReboot") === "no", "alpha reboot " + Fleet.text(test, "alpha", "nodeReboot"));
            }
        },
        Shots.withBanner(test, "fleet-restarted", "fleetUpkeepResult"),
        {
            name: "fleet restart has nothing to do",
            run: () => menu(test, "fleetRestart").trigger(),
            timeout: 10000,
            until: () => sheet(test).opened,
            then: () => {
                test.check(sheet(test).nodes.length === 0, "restarts " + sheet(test).nodes.join());
                test.check(!sheet(test).customFooterActions[0].enabled, "an empty restart can start");
                sheet(test).close();
            },
            delay: 300
        },
        {
            name: "fleet deploy for the next boot",
            run: () => menu(test, "fleetNextBoot").trigger(),
            timeout: 10000,
            until: () => Fleet.sheet(test).opened,
            then: () => {
                test.check(Fleet.inSheet(test, "deployGoal").currentValue === "boot", "goal " + Fleet.inSheet(test, "deployGoal").currentValue);
                Fleet.sheet(test).close();
                fleet().dismiss_results();
            },
            delay: 300
        }
    ];
}
