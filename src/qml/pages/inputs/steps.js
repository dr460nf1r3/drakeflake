.pragma library

const order = ["preview", "update", "build", "compare", "apply", "commit"];

// `previewing` and `preview` come from the inputs model, the rest from its guided update.
function current(previewing, preview, guided) {
    if (guided.state !== "idle")
        return guided.step;

    return previewing || !preview || preview.error.length > 0 ? "preview" : "update";
}

function stateOf(name, previewing, preview, guided) {
    if (guided.state === "applied")
        return name === "commit" && guided.commit !== "committed" ? "skipped" : "done";

    if (guided.state === "put-back")
        return name === "preview" ? "done" : "waiting";

    const at = order.indexOf(current(previewing, preview, guided));
    const index = order.indexOf(name);

    if (index !== at)
        return index < at ? "done" : "waiting";

    if (guided.state === "failed" || (name === "preview" && preview && preview.error.length > 0))
        return "failed";

    return guided.state === "running" || previewing ? "running" : "waiting";
}

function applied(guided) {
    const done = committed(guided.commit);
    return guided.reboot ? qsTr("%1 Restart the computer to use the new kernel.").arg(done) : done;
}

function committed(commit) {
    switch (commit) {
    case "committed":
        return qsTr("The new system runs, and flake.lock is committed.");
    case "unchanged":
        return qsTr("The new system runs. flake.lock has no changes to commit.");
    case "off":
        return qsTr("The new system runs. flake.lock is not committed, because automatic commits are off.");
    case "no-repository":
        return qsTr("The new system runs. flake.lock is not committed, because the flake is not in a git repository.");
    default:
        return qsTr("The new system runs, but flake.lock could not be committed. See the Console for details.");
    }
}

// What the Inputs page says about an update whose page is closed.
function summary(guided) {
    switch (guided.state) {
    case "running":
        return qsTr("A guided update is running.");
    case "ready":
        return qsTr("A guided update built the new system. It waits for you to apply it.");
    case "applied":
        return qsTr("The guided update finished. %1").arg(applied(guided));
    case "cancelled":
        return qsTr("The guided update was stopped before its end.");
    case "failed":
        return qsTr("The guided update failed.");
    default:
        return "";
    }
}
