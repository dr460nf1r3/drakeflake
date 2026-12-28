.pragma library
.import "fleetshots.js" as Shots

// The hive suite runs colmena as a stub (DRAKEFLAKE_COLMENA) that prints recorded output.

function page(test) {
    return test.app.pageStack.items[0];
}

function names(nodes) {
    return nodes.map(node => node.name).join(",");
}

function row(test, name) {
    return test.findChild(page(test), "fleetRow_" + name);
}

function text(test, name, child) {
    const found = test.findChild(row(test, name), child);
    return found ? found.text : "";
}

function reach(model, name) {
    const node = model.nodes.find(each => each.name === name);
    return node ? node.reach : "";
}

function visible(test, name, child) {
    const found = test.findChild(row(test, name), child);
    return found !== null && found.visible;
}

function trigger(test, objectName) {
    page(test).actions.find(action => action.objectName === objectName).trigger();
}

function sync(model, name) {
    const node = model.nodes.find(each => each.name === name);
    return node ? node.in_sync : "";
}

// The values of the last check stay in the rows, so only the start proves that a check runs.
function startsCheck(test, start, what) {
    start();
    test.check(test.app.fleetModel.checking, what + " started no check");
}

// The stub's systems: alpha runs a test deploy, so it is out of sync. delta's system throws.
function syncChecks(test) {
    const fleet = test.app.fleetModel;
    test.check(text(test, "alpha", "nodePending").startsWith("2 commits behind the flake."), "alpha pending " + text(test, "alpha", "nodePending"));
    test.check(text(test, "alpha", "nodePendingCommits").endsWith("beta: update the database"), "alpha pending commits " + text(test, "alpha", "nodePendingCommits"));
    test.check(text(test, "alpha", "nodeSync") === "out of sync", "alpha sync " + text(test, "alpha", "nodeSync"));
    test.check(sync(fleet, "beta") === "unknown", "offline beta sync " + sync(fleet, "beta"));
    test.check(text(test, "beta", "nodeSync") === "", "offline beta shows a sync value");
    test.check(sync(fleet, "gamma") === "unknown", "unchecked gamma sync " + sync(fleet, "gamma"));
    test.check(text(test, "delta", "nodeSync") === "", "delta says twice that it does not evaluate");
    test.check(!visible(test, "delta", "nodeSyncError"), "delta shows two errors");
}

function statusChecks(test) {
    test.check(text(test, "alpha", "nodeReach") === "online", "alpha reach " + text(test, "alpha", "nodeReach"));
    test.check(text(test, "alpha", "nodeState") === "degraded", "alpha state " + text(test, "alpha", "nodeState"));
    test.check(text(test, "alpha", "nodeTestLive") === "live", "alpha test live " + text(test, "alpha", "nodeTestLive"));
    test.check(text(test, "alpha", "nodeReboot") === "needed", "alpha reboot " + text(test, "alpha", "nodeReboot"));
    test.check(text(test, "alpha", "nodeFailedUnit_nginx.service") === "nginx.service", "alpha failed units " + text(test, "alpha", "nodeFailedUnit_nginx.service"));
    test.check(text(test, "alpha", "nodeValue_uptime") === "Uptime: up 1 day", "alpha uptime " + text(test, "alpha", "nodeValue_uptime"));
    test.check(text(test, "alpha", "nodeValue_commit").endsWith(", differs from the flake"), "alpha commit " + text(test, "alpha", "nodeValue_commit"));
    test.check(text(test, "alpha", "nodeValue_nixpkgs") === "nixpkgs: matches the lock", "alpha nixpkgs " + text(test, "alpha", "nodeValue_nixpkgs"));
    test.check(text(test, "alpha", "nodeChecked").length > 0, "alpha has no check time");
    test.check(text(test, "beta", "nodeReach") === "offline", "beta reach " + text(test, "beta", "nodeReach"));
    test.check(text(test, "beta", "nodeDetail") === "ssh: connect to host 192.0.2.12 port 2222: Connection timed out", "beta detail " + text(test, "beta", "nodeDetail"));
    test.check(!visible(test, "beta", "nodeState"), "offline beta shows a state");
    test.check(!visible(test, "delta", "nodeCheck"), "broken delta offers a check");
}

// The sheet runs nothing by itself. Only its Deploy button starts colmena, here the stub.
function sheet(test) {
    return page(test).deploySheet;
}

function inSheet(test, objectName) {
    return test.findChild(sheet(test).contentItem, objectName);
}

function command(test) {
    const field = inSheet(test, "deployCommand");
    return field ? field.text : "";
}

function select(test, name, on) {
    const box = test.findChild(row(test, name), "nodeSelect");
    if (box.checked !== on) {
        box.toggle();
        box.toggled();
    }
}

function confirm(test) {
    sheet(test).customFooterActions.find(action => action.objectName === "deployConfirm").trigger();
}

function steps(test) {
    const fleet = () => test.app.fleetModel;

    return [
        {
            name: "hive target",
            timeout: 600000,
            until: () => test.app.systemModel.target_ready || test.app.systemModel.target_error.length > 0,
            then: () => test.check(test.app.systemModel.target_error === "", "target error: " + test.app.systemModel.target_error)
        },
        {
            name: "hive detected",
            timeout: 600000,
            until: () => fleet().available && !fleet().loading,
            then: () => {
                test.check(fleet().problem === "", "fleet problem: " + fleet().message);
                test.check(names(fleet().nodes) === "alpha,beta,delta,gamma", "nodes " + names(fleet().nodes));
                test.check(fleet().version === "0.6.0", "colmena version " + fleet().version);
                test.check(test.app.globalDrawer.leaf("fleet").visible, "no Fleet entry in the drawer");
            }
        },
        {
            // status_refresh defaults to app, so the first check runs before the page opens.
            name: "fleet background check",
            timeout: 60000,
            until: () => !fleet().checking && reach(fleet(), "alpha") !== "unchecked",
            then: () => {
                test.check(reach(fleet(), "alpha") === "online", "alpha is " + reach(fleet(), "alpha"));
                test.check(reach(fleet(), "beta") === "offline", "beta is " + reach(fleet(), "beta"));
                test.check(fleet().status_message === "", "status problem: " + fleet().status_message);
                test.check(fleet().attention_count >= 2, "attention count " + fleet().attention_count);
                test.check(fleet().nodes.every(node => node.in_sync === "") && !fleet().comparing, "the background check compared with the flake");
                const entry = test.app.globalDrawer.leaf("fleet").text;
                test.check(entry === "Fleet (" + fleet().attention_count + ")", "drawer entry " + entry);
            }
        },
        {
            name: "fleet page",
            run: () => test.app.globalDrawer.leaf("fleet").trigger(),
            // The list creates its rows after the next layout, not inside trigger().
            until: () => row(test, "gamma") !== null,
            timeout: 10000,
            then: () => {
                test.check(test.app.section === "fleet", "section is " + test.app.section);
                test.check(text(test, "alpha", "nodeTarget") === "root@192.0.2.11", "alpha target " + text(test, "alpha", "nodeTarget"));
                test.check(text(test, "beta", "nodeTarget") === "deploy@192.0.2.12:2222", "beta target " + text(test, "beta", "nodeTarget"));
                test.check(text(test, "gamma", "nodeTarget") === "local only", "gamma target " + text(test, "gamma", "nodeTarget"));
                test.check(test.findChild(row(test, "delta"), "nodeBroken").visible, "delta is not marked as broken");
                test.check(text(test, "delta", "nodeError") === "delta has no address yet", "delta error " + text(test, "delta", "nodeError"));
                test.check(text(test, "alpha", "nodeValue_system") === "System: x86_64-linux" && text(test, "alpha", "nodeValue_keys").startsWith("Keys: "), "alpha facts " + text(test, "alpha", "nodeValue_system"));
                test.check(text(test, "beta", "nodeValue_system").indexOf("builds on the node") >= 0, "beta facts " + text(test, "beta", "nodeValue_system"));
                test.check(test.shownAsPlainText(test.findChild(row(test, "alpha"), "nodeName")), "node name is not plain text");
                test.check(!!test.findChild(row(test, "alpha"), "nodeTag_edge"), "alpha has no edge tag");
                test.check(test.findText(page(test), "fleetSummary", "4 nodes · colmena 0.6.0") !== null, "no node summary");
                statusChecks(test);
                test.shot("fleet-page");
            }
        },
        {
            name: "fleet check all",
            run: () => startsCheck(test, () => trigger(test, "fleetCheckAll"), "Check All Nodes"),
            timeout: 60000,
            until: () => !fleet().checking,
            then: () => {
                test.check(page(test).checkError === "", "check all refused: " + page(test).checkError);
                test.check(fleet().status_message === "", "status problem: " + fleet().status_message);
                statusChecks(test);
                test.shot("fleet-check-all");
            }
        },
        {
            name: "fleet checking one node",
            run: () => test.findChild(row(test, "alpha"), "nodeCheck").clicked(),
            timeout: 10000,
            until: () => visible(test, "alpha", "nodeChecking"),
            then: () => {
                test.check(visible(test, "alpha", "nodeCheckingBusy"), "alpha shows no busy indicator while it is checked");
                test.check(visible(test, "alpha", "nodeReach"), "alpha hides its old status while it is checked");
                test.check(!visible(test, "beta", "nodeChecking"), "beta shows a check that does not read it");
                test.shot("fleet-checking");
            }
        },
        {
            name: "fleet check of one node ends",
            timeout: 60000,
            until: () => !fleet().checking,
            then: () => test.check(!visible(test, "alpha", "nodeChecking"), "alpha still shows the check after it ended")
        },
        {
            name: "fleet check one offline node",
            run: () => startsCheck(test, () => test.findChild(row(test, "beta"), "nodeCheck").clicked(), "the button of beta"),
            timeout: 60000,
            until: () => !fleet().checking,
            then: () => {
                test.check(page(test).checkError === "", "check of beta refused: " + page(test).checkError);
                test.check(reach(fleet(), "beta") === "offline", "beta is " + reach(fleet(), "beta"));
                test.check(reach(fleet(), "alpha") === "online", "alpha lost its status: " + reach(fleet(), "alpha"));
            }
        },
        {
            name: "fleet compare with flake",
            run: () => trigger(test, "fleetCompare"),
            timeout: 60000,
            until: () => !fleet().comparing && text(test, "alpha", "nodeSync").length > 0,
            then: () => {
                test.check(page(test).compareError === "", "compare refused: " + page(test).compareError);
                test.check(fleet().compare_message === "", "compare problem: " + fleet().compare_message);
                syncChecks(test);
                const entry = test.app.globalDrawer.leaf("fleet").text;
                test.check(entry === "Fleet (" + fleet().attention_count + ")", "drawer entry " + entry);
                test.shot("fleet-compare");
            }
        },
        {
            name: "fleet tag filter",
            run: () => test.findChild(row(test, "alpha"), "nodeTag_web").clicked(),
            delay: 300,
            then: () => {
                test.check(names(page(test).shown) === "alpha,gamma", "shown for web: " + names(page(test).shown));
                test.check(test.findText(page(test), "fleetSummary", "2 of 4 nodes") !== null, "no filtered summary");
                test.shot("fleet-tag-filter");
            }
        },
        {
            name: "fleet tag cleared",
            run: () => test.findChild(page(test), "fleetTagClear").clicked(),
            delay: 300,
            then: () => test.check(names(page(test).shown) === "alpha,beta,delta,gamma", "shown after clearing: " + names(page(test).shown))
        },
        {
            name: "fleet read again",
            run: () => trigger(test, "fleetReload"),
            timeout: 600000,
            until: () => !fleet().loading,
            then: () => {
                test.check(fleet().problem === "", "fleet problem after reading again: " + fleet().message);
                test.check(names(fleet().nodes) === "alpha,beta,delta,gamma", "nodes after reading again " + names(fleet().nodes));
            }
        },
        {
            // The flake did not change, so the stored comparison comes back without running colmena.
            name: "fleet read again keeps the comparison",
            timeout: 30000,
            until: () => sync(fleet(), "alpha") !== "" && text(test, "alpha", "nodeSync").length > 0,
            then: () => {
                test.check(!fleet().comparing, "reading again started a comparison");
                syncChecks(test);
            }
        }
    ].concat(deploySteps(test));
}

// alpha deploys with the stub. beta's host does not answer, so its build fails with ssh's 255.
function deploySteps(test) {
    const fleet = () => test.app.fleetModel;
    const ended = () => sheet(test).refusal !== "" || (!fleet().deploying && fleet().deploy_result !== "" && !fleet().comparing);

    return [
        {
            name: "fleet deploy sheet",
            run: () => {
                select(test, "alpha", true);
                trigger(test, "fleetDeploy");
            },
            timeout: 10000,
            until: () => sheet(test).opened,
            then: () => {
                test.check(!test.findChild(row(test, "gamma"), "nodeSelect").enabled, "local-only gamma can be selected");
                test.check(!test.findChild(row(test, "delta"), "nodeSelect").enabled, "broken delta can be selected");
                test.check(inSheet(test, "deployNodes").text === "Deploys to: alpha", "sheet nodes " + inSheet(test, "deployNodes").text);
                test.check(command(test) === "colmena --color never apply --verbose --on alpha switch", "command " + command(test));
                inSheet(test, "deployGoal").picked("boot");
                inSheet(test, "deployParallel").value = 2;
                inSheet(test, "deployParallel").valueModified();
                test.check(command(test) === "colmena --color never apply --verbose --parallel 2 --on alpha boot", "changed command " + command(test));
                test.check(fleet().deploy_result === "", "a deploy ran before the confirm: " + fleet().deploy_result);
                test.check(inSheet(test, "deployMore").text === "More Options (1 Changed)", "folded options " + inSheet(test, "deployMore").text);
                test.shot("fleet-deploy-sheet");
            },
            delay: 300
        },
        {
            name: "fleet deploy one node",
            run: () => {
                // The stub builds the system alpha runs only for a test deploy, so this one ends healthy.
                inSheet(test, "deployGoal").picked("test");
                inSheet(test, "deployParallel").value = 10;
                inSheet(test, "deployParallel").valueModified();
                confirm(test);
            },
            timeout: 60000,
            until: ended,
            then: () => {
                test.check(!sheet(test).opened, "the sheet stayed open: " + sheet(test).refusal);
                test.check(fleet().deploy_result === "succeeded", "alpha deploy " + fleet().deploy_result);
                test.check(text(test, "alpha", "nodeDeploy") === "deployed", "alpha progress " + text(test, "alpha", "nodeDeploy"));
                test.check(test.findChild(page(test), "fleetDeployResult").visible, "no deploy result banner");
                test.check(reach(fleet(), "alpha") === "online", "alpha after the deploy is " + reach(fleet(), "alpha"));
                test.check(text(test, "alpha", "nodeHealth") === "healthy after the deploy", "alpha health " + text(test, "alpha", "nodeHealth"));
                test.check(visible(test, "alpha", "nodeRollback"), "alpha offers no roll back after a recorded deploy");
            }
        },
        Shots.withBanner(test, "fleet-deployed", "fleetDeployResult")].concat(rollbackSteps(test, ended), [
        {
            name: "fleet deploy sheet for an offline node",
            run: () => {
                select(test, "alpha", false);
                select(test, "beta", true);
                trigger(test, "fleetDeploy");
            },
            timeout: 10000,
            until: () => sheet(test).opened,
            then: () => test.check(command(test) === "colmena --color never apply --verbose --on beta switch", "beta command " + command(test))
        },
        {
            name: "fleet deploy fails for an offline node",
            run: () => confirm(test),
            timeout: 60000,
            until: ended,
            then: () => {
                test.check(fleet().deploy_result === "failed", "beta deploy " + fleet().deploy_result);
                test.check(text(test, "beta", "nodeDeploy") === "deploy failed", "beta progress " + text(test, "beta", "nodeDeploy"));
                test.check(text(test, "beta", "nodeDeployError") === "Child process exited with error code: 255", "beta error " + text(test, "beta", "nodeDeployError"));
                test.check(text(test, "alpha", "nodeDeploy") === "", "alpha keeps the progress of the last run");
                test.check(fleet().nodes.some(node => node.name === "beta" && node.unrecorded === true), "offline beta is not marked as unrecorded");
                test.check(!visible(test, "beta", "nodeRollback"), "offline beta offers a roll back without a record");
            }
        },
        Shots.withBanner(test, "fleet-deploy-failed", "fleetDeployResult")]);
}

// A switch builds a system that the stateless stub never reports as running, so the health check fails and offers the roll back.
function rollbackSteps(test, ended) {
    const fleet = () => test.app.fleetModel;
    const rollback = () => fleet().rollback || {};
    const rollbackSheet = () => page(test).rollbackSheet;
    const recorded = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-test";

    return [
        {
            name: "fleet switch sheet",
            run: () => trigger(test, "fleetDeploy"),
            timeout: 10000,
            until: () => sheet(test).opened,
            then: () => inSheet(test, "deployGoal").picked("switch")
        },
        {
            name: "fleet switch leaves alpha unhealthy",
            run: () => confirm(test),
            timeout: 60000,
            until: ended,
            then: () => {
                test.check(fleet().deploy_result === "succeeded", "alpha switch " + fleet().deploy_result);
                test.check(text(test, "alpha", "nodeHealth") === "not healthy after the deploy", "alpha health " + text(test, "alpha", "nodeHealth"));
                test.check(text(test, "alpha", "nodeHealthReason_0").startsWith("runs another system than the deploy built"), "alpha reason " + text(test, "alpha", "nodeHealthReason_0"));
                test.check(test.findChild(page(test), "fleetDeployResult").text.indexOf("not healthy") >= 0, "the banner does not name the unhealthy node");
                test.check(visible(test, "alpha", "nodeRollback"), "unhealthy alpha offers no roll back");
            }
        },
        Shots.withBanner(test, "fleet-unhealthy", "fleetDeployResult"),
        {
            name: "fleet roll back sheet",
            run: () => test.findChild(row(test, "alpha"), "nodeRollback").clicked(),
            timeout: 10000,
            until: () => rollbackSheet().opened,
            then: () => {
                const target = test.findChild(rollbackSheet().contentItem, "rollbackTarget");
                test.check(target.text === recorded, "roll back target " + target.text);
                test.check(rollback().running !== true, "a roll back started before the confirm");
                test.shot("fleet-rollback-sheet");
            },
            delay: 300
        },
        {
            name: "fleet roll back alpha",
            run: () => rollbackSheet().customFooterActions.find(action => action.objectName === "rollbackConfirm").trigger(),
            timeout: 60000,
            until: () => rollbackSheet().refusal !== "" || (rollback().running !== true && (rollback().result || "") !== ""),
            then: () => {
                test.check(!rollbackSheet().opened, "the roll back sheet stayed open: " + rollbackSheet().refusal);
                test.check(rollback().result === "succeeded", "alpha roll back " + rollback().result + " " + rollback().detail);
                test.check(test.findChild(page(test), "fleetRollbackResult").visible, "no roll back result banner");
                test.check(!visible(test, "alpha", "nodeRollback"), "the record was kept after a roll back");
                test.check(!visible(test, "alpha", "nodeHealth"), "alpha keeps its health mark after the roll back");
            }
        },
        Shots.withBanner(test, "fleet-rolled-back", "fleetRollbackResult")];
}
