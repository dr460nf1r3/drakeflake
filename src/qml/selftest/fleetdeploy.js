.pragma library
.import "fleet.js" as Fleet
.import "fleetshots.js" as Shots

// Runs after the steps of fleetnodes.js: keys only, a reboot and the review before a deploy.

function inSheet(test, objectName) {
    return Fleet.inSheet(test, objectName);
}

function only(test, name) {
    for (const each of ["alpha", "beta"])
        Fleet.select(test, each, each === name);
}

function deployAlpha(test) {
    only(test, "alpha");
    Fleet.trigger(test, "fleetDeploy");
}

// The stub uploads alpha's keys. It writes no record and runs no health check.
function keySteps(test, ended) {
    const fleet = () => test.app.fleetModel;

    return [
        {
            name: "fleet keys only sheet",
            run: () => deployAlpha(test),
            timeout: 10000,
            until: () => Fleet.sheet(test).opened,
            then: () => {
                inSheet(test, "deployGoal").picked("upload_keys");
                test.check(Fleet.command(test) === "colmena --color never apply --verbose --on alpha upload-keys", "keys only command " + Fleet.command(test));
                test.check(!inSheet(test, "deploy_upload_keys").enabled, "keys only can turn off the keys");
                test.shot("fleet-keys-only-sheet");
            },
            delay: 300
        },
        {
            name: "fleet keys only uploads alpha's keys",
            run: () => Fleet.confirm(test),
            timeout: 60000,
            until: ended,
            then: () => {
                test.check(fleet().deploy_result === "succeeded", "keys only " + fleet().deploy_result);
                test.check(Fleet.text(test, "alpha", "nodeDeploy") === "keys uploaded", "alpha progress " + Fleet.text(test, "alpha", "nodeDeploy"));
                test.check(!Fleet.visible(test, "alpha", "nodeHealth"), "keys only got a health mark");
                test.check(test.app.consoleModel.log_text().indexOf(" apply --verbose --on alpha upload-keys") >= 0, "the Console has no keys only run");
            }
        },
        Shots.withBanner(test, "fleet-keys-only", "fleetDeployResult")];
}

// alpha gets a reboot of its own. Turning it on moves alpha's test goal to boot. The stub's boot
// builds a system alpha does not run, so the health check after the reboot finds another system.
function rebootSteps(test, ended) {
    const fleet = () => test.app.fleetModel;

    return [
        {
            name: "fleet reboot sheet",
            run: () => deployAlpha(test),
            timeout: 10000,
            until: () => Fleet.sheet(test).opened && inSheet(test, "deployChange_alpha") !== null,
            then: () => {
                inSheet(test, "deployGoal").picked("switch");
                inSheet(test, "deployChange_alpha").clicked();
                inSheet(test, "deployGoal_alpha").picked("test");
                const reboot = inSheet(test, "deploy_reboot_alpha");
                reboot.toggle();
                reboot.toggled();
                test.check(inSheet(test, "deployGoal_alpha").currentValue === "boot", "the reboot left alpha's goal at " + inSheet(test, "deployGoal_alpha").currentValue);
                test.check(Fleet.command(test) === "colmena --color never apply --verbose --reboot --on alpha boot", "reboot command " + Fleet.command(test));
                test.check(inSheet(test, "deployRebootWarning").visible, "the sheet does not warn about the reboot");
            },
            delay: 300
        },
        Shots.withMessage(test, "fleet-reboot-sheet", () => inSheet(test, "deployRebootWarning")),
        {
            name: "fleet reboot runs the health check after the boot",
            run: () => Fleet.confirm(test),
            timeout: 60000,
            until: ended,
            then: () => {
                const log = test.app.consoleModel.log_text();
                test.check(fleet().deploy_result === "succeeded", "reboot deploy " + fleet().deploy_result);
                test.check(log.indexOf(" apply --verbose --reboot --on alpha boot") >= 0, "the Console has no reboot run");
                test.check(Fleet.text(test, "alpha", "nodeHealth") === "not healthy after the deploy", "alpha health " + Fleet.text(test, "alpha", "nodeHealth"));
            }
        },
        Shots.withBanner(test, "fleet-rebooted", "fleetDeployResult"),
        {
            // The stub reads alpha as offline before this deploy, so an earlier deploy's record stays.
            name: "fleet deploy keeps the record of an earlier deploy",
            run: () => Fleet.page(test).toggleDetails("alpha"),
            timeout: 10000,
            until: () => Fleet.visible(test, "alpha", "nodeUnrecorded"),
            then: () => {
                const text = Fleet.text(test, "alpha", "nodeUnrecorded");
                test.check(text.endsWith("its roll back record is from an earlier one."), "alpha record notice " + text);
                test.shot("fleet-earlier-record");
            },
            delay: 300
        },
        {
            name: "fleet earlier record closed",
            run: () => Fleet.page(test).toggleDetails("alpha"),
            timeout: 10000,
            until: () => !Fleet.visible(test, "alpha", "nodeUnrecorded")
        },
        {
            name: "fleet reboot is remembered for alpha",
            run: () => Fleet.trigger(test, "fleetDeploy"),
            timeout: 10000,
            until: () => Fleet.sheet(test).opened && inSheet(test, "deploySummary_alpha") !== null,
            then: () => {
                test.check(inSheet(test, "deploySummary_alpha").text === "boot · built here · reboots", "alpha summary " + inSheet(test, "deploySummary_alpha").text);
                inSheet(test, "deployReset_alpha").clicked();
                test.check(!inSheet(test, "deployRebootWarning").visible, "the reset kept the reboot");
                Fleet.sheet(test).close();
            },
            delay: 300
        },
        {
            name: "fleet reboot sheet closed",
            timeout: 10000,
            until: () => !Fleet.sheet(test).visible,
            then: () => test.check(!fleet().deploying, "closing the sheet started a deploy")
        }
    ];
}

function reviewOf(test, name) {
    return (test.app.fleetModel.review.nodes || []).find(node => node.name === name) || {};
}

// The stub builds alpha and fails beta. alpha's system is not in this machine's store, so the
// review compares it only once alpha builds on itself.
function reviewSteps(test) {
    const fleet = () => test.app.fleetModel;
    const action = () => Fleet.sheet(test).customFooterActions.find(each => each.objectName === "deployReview");
    const reviewed = () => Fleet.sheet(test).refusal !== "" || (fleet().review.running === false && fleet().review.outcome !== "");

    return [
        {
            name: "fleet review sheet",
            run: () => {
                Fleet.select(test, "alpha", true);
                Fleet.select(test, "beta", true);
                Fleet.trigger(test, "fleetDeploy");
            },
            timeout: 10000,
            until: () => Fleet.sheet(test).opened,
            then: () => {
                test.check(action().enabled, "Review changes is disabled");
                test.check(!inSheet(test, "deployReviewList").visible, "the sheet shows an old review");
            },
            delay: 300
        },
        {
            name: "fleet review builds without a deploy",
            run: () => action().trigger(),
            timeout: 60000,
            until: reviewed,
            then: () => {
                const log = test.app.consoleModel.log_text();
                test.check(Fleet.sheet(test).refusal === "", "review refused: " + Fleet.sheet(test).refusal);
                test.check(/ --on [a-z,]*alpha[a-z,]* build$/m.test(log), "the Console has no build run");
                test.check(reviewOf(test, "alpha").result === "not_comparable", "alpha review " + reviewOf(test, "alpha").result);
                test.check(/--no-keys --on alpha dry-activate$/m.test(log), "the Console has no dry activation");
                test.check(((reviewOf(test, "alpha").checks || {}).units || {}).connection == "sshd.service", "alpha units " + JSON.stringify(reviewOf(test, "alpha").checks));
                test.check(reviewOf(test, "beta").result === "build_failed", "beta review " + reviewOf(test, "beta").result);
                test.check(!fleet().deploying, "the review started a deploy");
                test.check(inSheet(test, "deployReviewList").visible, "the sheet shows no review");
                test.shot("fleet-review");
            },
            delay: 300
        },
        {
            name: "fleet review is stale after a change",
            run: () => inSheet(test, "deployGoal").picked("boot"),
            timeout: 10000,
            until: () => Shots.settled(inSheet(test, "deployReviewStale")),
            then: () => test.shot("fleet-review-stale"),
            delay: 300
        },
        {
            name: "fleet review sheet closed",
            run: () => {
                // The sheet remembers its options when it closes, so the goal goes back first.
                inSheet(test, "deployGoal").picked("switch");
                Fleet.sheet(test).close();
            },
            timeout: 10000,
            until: () => !Fleet.sheet(test).visible,
            then: () => test.check(!fleet().deploying && fleet().review.running === false, "closing the sheet left a review or deploy running")
        },
        {
            name: "fleet review sheet of a node that builds on itself",
            run: () => deployAlpha(test),
            timeout: 10000,
            until: () => Fleet.sheet(test).opened && inSheet(test, "deployChange_alpha") !== null,
            then: () => {
                inSheet(test, "deployChange_alpha").clicked();
                inSheet(test, "deployBuildOn_alpha").picked("always");
            },
            delay: 300
        },
        {
            name: "fleet review compares on the node",
            run: () => action().trigger(),
            timeout: 60000,
            until: reviewed,
            then: () => {
                const alpha = reviewOf(test, "alpha");
                test.check(alpha.result === "changes" && alpha.lines.length === 2, "alpha review " + JSON.stringify(alpha));
                test.shot("fleet-review-on-node");
            },
            delay: 300
        },
        {
            name: "fleet review on the node closed",
            run: () => {
                inSheet(test, "deployReset_alpha").clicked();
                Fleet.sheet(test).close();
            },
            timeout: 10000,
            until: () => !Fleet.sheet(test).visible
        }
    ];
}

function toggle(test, objectName) {
    const box = inSheet(test, objectName);
    box.toggle();
    box.toggled();
}

function rollbackTarget(test, name) {
    return test.app.fleetModel.nodes.find(node => node.name === name).rollback?.target ?? "";
}

// beta is offline and goes first, so alpha's wave never starts.
function waveSteps(test, ended) {
    let before = "";

    return [
        {
            name: "fleet waves sheet",
            run: () => {
                Fleet.select(test, "alpha", true);
                Fleet.select(test, "beta", true);
                Fleet.trigger(test, "fleetDeploy");
            },
            timeout: 10000,
            until: () => Fleet.sheet(test).opened && inSheet(test, "deployFirst_beta") !== null,
            then: () => {
                toggle(test, "deployFirst_beta");
                test.check(inSheet(test, "deployWaves").text.startsWith("Waves: beta → alpha."), "waves " + inSheet(test, "deployWaves").text);
                test.check(Fleet.command(test).split("\n").length === 2, "waves command " + Fleet.command(test));
            }
        },
        {
            name: "fleet rare deploy options",
            run: () => inSheet(test, "deployMore").clicked(),
            timeout: 10000,
            until: () => inSheet(test, "deployRare").visible && inSheet(test, "deployWaves").visible,
            then: () => test.check(inSheet(test, "deployMore").text === "Fewer Options", "the button says " + inSheet(test, "deployMore").text),
            delay: 500
        },
        {
            name: "fleet waves sheet picture",
            run: () => test.shot("fleet-waves-sheet"),
            delay: 500
        },
        {
            name: "fleet failed wave stops the deploy",
            run: () => {
                before = rollbackTarget(test, "alpha");
                Fleet.confirm(test);
            },
            timeout: 60000,
            until: ended,
            then: () => {
                test.check(test.app.fleetModel.deploy_result === "failed", "waves " + test.app.fleetModel.deploy_result);
                test.check(Fleet.text(test, "alpha", "nodeDeploy") === "not started", "alpha progress " + Fleet.text(test, "alpha", "nodeDeploy"));
                test.check(rollbackTarget(test, "alpha") === before, "a deploy that never reached alpha changed where it goes back to");
            }
        }
    ];
}

// The stub's alpha runs the new system once the timer activated it, so it is healthy and keeps it.
function timerSteps(test, ended) {
    return [
        {
            name: "fleet safety timer sheet",
            run: () => deployAlpha(test),
            timeout: 10000,
            until: () => Fleet.sheet(test).opened,
            then: () => {
                toggle(test, "deploy_safety_timer");
                test.check(inSheet(test, "deployGuarded").text.startsWith("Safety timer: alpha."), "guarded " + inSheet(test, "deployGuarded").text);
                test.check(Fleet.command(test) === "colmena --color never apply --verbose --no-keys --on alpha dry-activate\ncolmena --color never apply --verbose --on alpha upload-keys", "timer command " + Fleet.command(test));
            }
        },
        {
            name: "fleet safety timer sheet picture",
            timeout: 10000,
            until: () => inSheet(test, "deployGuarded").visible,
            then: () => test.shot("fleet-timer-sheet"),
            delay: 500
        },
        {
            name: "fleet safety timer keeps a healthy node",
            run: () => Fleet.confirm(test),
            timeout: 60000,
            until: ended,
            then: () => {
                const log = test.app.consoleModel.log_text();
                test.check(test.app.fleetModel.deploy_result === "succeeded", "timer deploy " + test.app.fleetModel.deploy_result);
                test.check(log.indexOf("activating alpha with a safety timer") >= 0, "the Console has no safety timer");
                test.check(Fleet.text(test, "alpha", "nodeHealth") === "healthy after the deploy", "alpha health " + Fleet.text(test, "alpha", "nodeHealth"));
            }
        },
        Shots.withBanner(test, "fleet-timer", "fleetDeployResult")];
}

function steps(test) {
    const fleet = () => test.app.fleetModel;
    const ended = () => Fleet.sheet(test).refusal !== "" || (!fleet().deploying && fleet().deploy_result !== "" && !fleet().comparing);

    return keySteps(test, ended).concat(rebootSteps(test, ended), reviewSteps(test), waveSteps(test, ended), timerSteps(test, ended), [
        {
            name: "overview of a host that is not this machine",
            run: () => test.app.showSection("overview"),
            then: () => {
                test.check(!test.findChild(test.app.pageStack.items[0].flickable, "runningLabel").visible, "the generation of this machine is shown for " + test.app.systemModel.host);
                test.shot("overview-other-host");
            },
            delay: 1500
        },
        {
            name: "back to the fleet",
            run: () => test.app.showSection("fleet"),
            until: () => Fleet.page(test).selected !== undefined
        }
    ]);
}
