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
