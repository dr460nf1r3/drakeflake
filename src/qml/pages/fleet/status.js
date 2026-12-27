.pragma library
.import "../../main/helpers.js" as Helpers

const SECONDS_PER_MINUTE = 60;
const SECONDS_PER_HOUR = 3600;
const SECONDS_PER_DAY = 86400;

// The model sends -1 for a number the node did not report.
function known(value) {
    return typeof value === "number" && value >= 0;
}

function joined(parts) {
    return parts.filter(part => part.length > 0).join(" · ");
}

function reachText(reach) {
    switch (reach) {
    case "online":
        return qsTr("online");
    case "offline":
        return qsTr("offline");
    case "failed":
        return qsTr("check failed");
    default:
        return "";
    }
}

function uptime(seconds) {
    if (!known(seconds))
        return "";

    const days = Math.floor(seconds / SECONDS_PER_DAY);
    if (days >= 1)
        return days === 1 ? qsTr("up 1 day") : qsTr("up %1 days").arg(days);

    const hours = Math.floor(seconds / SECONDS_PER_HOUR);
    if (hours >= 1)
        return hours === 1 ? qsTr("up 1 hour") : qsTr("up %1 hours").arg(hours);

    const minutes = Math.floor(seconds / SECONDS_PER_MINUTE);
    return minutes === 1 ? qsTr("up 1 minute") : qsTr("up %1 minutes").arg(minutes);
}

function disk(row) {
    return joined([known(row.root_free) ? qsTr("/ %1 free").arg(Helpers.gib(row.root_free)) : "", known(row.nix_free) ? qsTr("/nix %1 free").arg(Helpers.gib(row.nix_free)) : ""]);
}

// The commit value of the row details, which says what the short cell only colours.
function commit(row) {
    const revision = Helpers.shortRev(row.revision);

    switch (row.commit) {
    case "matches":
        return qsTr("matches the flake");
    case "differs":
        return qsTr("%1, differs from the flake").arg(revision);
    case "dirty":
        return qsTr("matches, built from uncommitted changes");
    case "not_recorded":
        return qsTr("not recorded");
    default:
        return revision;
    }
}

function pendingText(pending) {
    if (!pending || (pending.behind === 0 && pending.ahead === 0))
        return "";

    const parts = [];
    if (pending.behind > 0) {
        parts.push(pending.behind === 1 ? qsTr("1 commit behind the flake.") : qsTr("%1 commits behind the flake.").arg(pending.behind));
        if (pending.effect === "same")
            parts.push(qsTr("Nothing in this node changes with them, so it needs no deploy."));
        else if (pending.effect === "differs")
            parts.push(qsTr("They change this node."));
        else
            parts.push(qsTr("Compare with Flake tells whether they change this node."));
    }
    if (pending.ahead > 0)
        parts.push(pending.ahead === 1 ? qsTr("The node runs 1 commit that is not in the checked out branch.") : qsTr("The node runs %1 commits that are not in the checked out branch.").arg(pending.ahead));
    return parts.join(" ");
}

function nixpkgs(row) {
    const revision = Helpers.shortRev(row.nixpkgs_revision);

    switch (row.nixpkgs) {
    case "matches":
        return qsTr("matches the lock");
    case "differs":
        return qsTr("%1, differs from the lock").arg(revision);
    default:
        return revision;
    }
}

// The state of a node in the running or the last deploy. Empty when the node was not deployed.
function deployText(state, goal) {
    switch (state) {
    case "waiting":
        return qsTr("deploy waiting");
    case "evaluating":
        return qsTr("evaluating");
    case "building":
        return qsTr("building");
    case "pushing":
        return qsTr("copying to the node");
    case "keys":
        return qsTr("uploading keys");
    case "activating":
        return qsTr("activating");
    case "rebooting":
        return qsTr("rebooting");
    case "done":
        return deployedText(goal);
    case "failed":
        return qsTr("deploy failed");
    case "stopped":
        return qsTr("deploy stopped");
    case "not_started":
        return qsTr("not started");
    default:
        return "";
    }
}

// What a finished deploy did to the node, as some goals leave its system as it was.
function deployedText(goal) {
    switch (goal) {
    case "build":
        return qsTr("built");
    case "push":
        return qsTr("copied to the node");
    case "dry_activate":
        return qsTr("dry activation done");
    case "upload_keys":
        return qsTr("keys uploaded");
    default:
        return qsTr("deployed");
    }
}

// Why a node of a later colmena run of the deploy did not start.
function skippedText(reason) {
    switch (reason) {
    case "earlier_run_failed":
        return qsTr("An earlier colmena run of this deploy failed, so the run of this node did not start.");
    case "unhealthy_wave":
        return qsTr("A node of the wave before is not healthy, so the wave of this node did not start.");
    case "not_activated":
        return qsTr("Another node of this wave failed before the safety timer started. The new system was copied here but not activated.");
    case "cancelled":
        return qsTr("The deploy was cancelled before the run of this node started.");
    default:
        return "";
    }
}

function deployTone(state) {
    switch (state) {
    case "done":
        return "positive";
    case "failed":
        return "negative";
    case "stopped":
    case "not_started":
        return "warning";
    default:
        return "info";
    }
}

// One reason of a node that is not healthy after a deploy. `detail` comes from the node.
function healthReason(reason, detail) {
    switch (reason) {
    case "offline":
        return qsTr("did not answer before the wait after the deploy ended");
    case "check_failed":
        return qsTr("its status could not be read");
    case "other_system":
        return detail.length > 0 ? qsTr("runs another system than the deploy built: %1").arg(detail) : qsTr("runs another system than the deploy built");
    case "state_worse":
        return qsTr("its state went from running to %1").arg(detail);
    case "new_failed_units":
        return qsTr("units that failed after the deploy: %1").arg(detail);
    default:
        return reason;
    }
}

function rollbackGoal(goal) {
    switch (goal) {
    case "switch":
        return qsTr("The roll back makes this system the boot default and activates it now, as the deploy did.");
    case "boot":
        return qsTr("The roll back makes this system the boot default again. The node runs it after the next reboot.");
    case "test":
        return qsTr("The roll back activates this system until the next reboot. The boot default stays as it is, as the test deploy left it.");
    default:
        return goal;
    }
}

// How the last roll back ended. `node` comes from the hive.
function rollbackResult(result, node) {
    switch (result) {
    case "":
        return qsTr("Rolling back %1. The Console shows the output of colmena.").arg(node);
    case "succeeded":
        return qsTr("%1 was rolled back to the system it ran before the deploy.").arg(node);
    case "system_gone":
        return qsTr("%1 was not rolled back: the recorded system is no longer on the node. The garbage collector removed it.").arg(node);
    case "unreachable":
        return qsTr("%1 was not rolled back: colmena could not reach the node.").arg(node);
    case "failed":
        return qsTr("The roll back of %1 failed. The Console shows the output of colmena.").arg(node);
    case "cancelled":
        return qsTr("The roll back of %1 was cancelled. A node that was activating can be left half switched.").arg(node);
    default:
        return qsTr("The roll back of %1 did not start. The Console says why.").arg(node);
    }
}

function bootstrapResult(bootstrap) {
    const node = bootstrap.node || "";
    switch (bootstrap.running === true ? "" : bootstrap.result || "") {
    case "":
        return qsTr("Installing NixOS on %1. The Console shows the output of nixos-anywhere.").arg(node);
    case "succeeded":
        if ((bootstrap.hardware || "").length > 0)
            return qsTr("NixOS is installed on %1. nixos-anywhere wrote %2, and the flake is read again.").arg(node).arg(bootstrap.hardware);
        return qsTr("NixOS is installed on %1.").arg(node);
    case "failed":
        return qsTr("The install on %1 failed. The Console shows the output of nixos-anywhere.").arg(node);
    case "cancelled":
        if (bootstrap.wiped === true)
            return qsTr("The install on %1 was cancelled. Its disks can be half written. Run the install again to finish it.").arg(node);
        return qsTr("The install on %1 was cancelled before its disks were formatted.").arg(node);
    default:
        if ((bootstrap.detail || "").length > 0)
            return qsTr("nixos-anywhere did not start for %1. %2").arg(node).arg(bootstrap.detail);
        return qsTr("nixos-anywhere did not start for %1. The Console says why.").arg(node);
    }
}

// Where a node of the last maintenance is. `detail` is the space Nix freed there.
function upkeepText(chore, state, detail) {
    const restart = chore === "restart";
    switch (state) {
    case "waiting":
        return qsTr("waiting");
    case "running":
        return restart ? qsTr("restarting") : qsTr("collecting garbage");
    case "coming_back":
        return qsTr("coming back");
    case "done":
        if (restart)
            return qsTr("restarted");
        return detail.length > 0 ? qsTr("freed %1").arg(detail) : qsTr("garbage collected");
    case "failed":
        return restart ? qsTr("restart failed") : qsTr("collection failed");
    case "not_started":
        return qsTr("not started");
    case "stopped":
        return qsTr("cancelled");
    default:
        return "";
    }
}

function upkeepResult(upkeep) {
    const restart = upkeep.chore === "restart";
    switch (upkeep.running === true ? "" : upkeep.result || "") {
    case "":
        return restart ? qsTr("Restarting nodes. The next ones start when the ones before are healthy.") : qsTr("Collecting garbage. The Console shows the output of Nix.");
    case "succeeded":
        return restart ? qsTr("Every node restarted and is healthy.") : qsTr("Garbage was collected on every node.");
    case "cancelled":
        return restart ? qsTr("The restarts were cancelled. A node that was restarting still comes back by itself.") : qsTr("The garbage collection was cancelled. It can still run on a node.");
    default:
        return restart ? qsTr("The restarts stopped at a problem. The details of the failed rows say why.") : qsTr("The garbage collection failed on some nodes. The details of their rows say why.");
    }
}

function healthText(health) {
    switch (health) {
    case "healthy":
        return qsTr("healthy after the deploy");
    case "unhealthy":
        return qsTr("not healthy after the deploy");
    default:
        return "";
    }
}

function stateTone(state) {
    switch (state) {
    case "running":
        return "positive";
    case "degraded":
        return "negative";
    default:
        return "warning";
    }
}

// The node's own state, shown only while no health check result says more.
function nodeState(row) {
    if (row.reach !== "online" || (row.health || "").length > 0)
        return "";
    return row.state === "not_nixos" ? qsTr("not NixOS") : row.state || "";
}

function brokenText(row) {
    return row.broken === true ? qsTr("does not evaluate") : "";
}

// Every text the State cell shows, in its order.
function stateTexts(row) {
    const upkeep = upkeepText(row.upkeep_chore, row.upkeep || "", row.upkeep_detail || "");
    const health = upkeep.length > 0 ? "" : healthText(row.health || "");
    return [brokenText(row), deployText(row.deploy || "", row.deploy_goal || ""), upkeep, health, nodeState(row)].filter(text => text.length > 0);
}
