.pragma library

function isRetrying(unit) {
    return unit.sub === "auto-restart";
}

// systemd's own words are for people who know it. An unknown one is shown as it is.
function text(unit) {
    if (isRetrying(unit))
        return qsTr("keeps crashing");

    switch (unit.active) {
    case "active":
        return unit.sub === "running" ? qsTr("running") : unit.sub === "waiting" ? qsTr("waiting") : qsTr("active");
    case "reloading":
        return qsTr("reloading");
    case "failed":
        return qsTr("failed");
    case "activating":
        return qsTr("starting");
    case "deactivating":
        return qsTr("stopping");
    case "inactive":
        return qsTr("not running");
    default:
        return unit.active;
    }
}

function tone(unit) {
    if (isRetrying(unit) || unit.active === "failed")
        return "negative";

    switch (unit.active) {
    case "active":
        return "positive";
    case "inactive":
        return "neutral";
    default:
        return "info";
    }
}

function reason(result) {
    switch (result) {
    case "":
    case "success":
        return "";
    case "exit-code":
        return qsTr("The program ended with an error.");
    case "signal":
        return qsTr("The program was ended by a signal.");
    case "core-dump":
        return qsTr("The program crashed.");
    case "timeout":
        return qsTr("The program took too long to start or stop.");
    case "watchdog":
        return qsTr("The program stopped answering.");
    case "oom-kill":
        return qsTr("The program was ended because memory ran out.");
    case "start-limit-hit":
        return qsTr("The program crashed too often in a short time, so systemd gave up.");
    case "resources":
        return qsTr("systemd could not prepare the start, for example because of a missing file or user.");
    default:
        return qsTr("systemd names this reason: %1").arg(result);
    }
}

function details(unit) {
    const lines = [reason(unit.result ?? "")];

    if (unit.load === "not-found")
        lines.push(qsTr("systemd does not know this unit."));

    if (unit.restarts > 0)
        lines.push(unit.restarts === 1 ? qsTr("systemd started it again once.") : qsTr("systemd started it again %1 times.").arg(unit.restarts));

    return lines.filter(line => line.length > 0).join(" ");
}

function actionText(action, unit) {
    switch (action) {
    case "start":
        return qsTr("Start");
    case "stop":
        return qsTr("Stop…");
    case "restart":
        return asksFirst(action, unit) ? qsTr("Restart…") : qsTr("Restart");
    case "reload":
        return qsTr("Reload Its Settings");
    default:
        return action;
    }
}

function actionIcon(action) {
    switch (action) {
    case "start":
        return "media-playback-start";
    case "stop":
        return "media-playback-stop";
    case "restart":
        return "system-reboot";
    default:
        return "view-refresh";
    }
}

function asksFirst(action, unit) {
    return action === "stop" || (action === "restart" && unit.disruptive);
}

function warning(action, unit) {
    const lines = [];

    if (unit.disruptive)
        lines.push(qsTr("This can end your session or cut the network."));

    if (action === "stop")
        lines.push(qsTr("The next start of the computer or the next switch can bring it back. To turn it off for good, change its option."));

    return lines.join("\n\n");
}
