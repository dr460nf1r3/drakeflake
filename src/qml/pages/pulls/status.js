.pragma library

function isReached(pull, name) {
    return pull.steps.some(entry => entry.step === name && entry.reached);
}

function stepLabel(entry) {
    switch (entry.step) {
    case "merged":
        return qsTr("Merged");
    case "lock":
        return qsTr("Your lock");
    case "running":
        return qsTr("Running");
    default:
        return entry.branch;
    }
}

function noteText(pull) {
    switch (pull.note ? pull.note.kind : "") {
    case "no-input":
        return qsTr("This flake has no input “%1” for %2 anymore.").arg(pull.input).arg(pull.repo);
    case "other-branch":
        return qsTr("It goes to the branch %1, but the input %2 follows %3. An update does not bring it.").arg(pull.note.base).arg(pull.input).arg(pull.note.follows);
    case "pinned":
        return qsTr("The input %1 is pinned to a fixed revision. An update does not bring it.").arg(pull.input);
    default:
        return "";
    }
}

function waitsForRebuild(pull) {
    const missing = pull.steps.find(entry => !entry.reached);
    return !pull.unchecked && missing !== undefined && missing.step === "running";
}

// One sentence on what the pull request waits for.
function text(pull) {
    if (pull.state === "closed")
        return qsTr("Closed without a merge.");

    if (pull.note && pull.note.kind === "no-input")
        return noteText(pull);

    const missing = pull.steps.find(entry => !entry.reached);

    if (pull.state === "merged" && !missing)
        return isReached(pull, "running") ? qsTr("The running system has it.") : qsTr("Your flake.lock has it.");

    if (pull.unchecked)
        return missing.step === "running" ? qsTr("Your flake.lock has it. The running system is not checked yet.") : qsTr("The current flake.lock is not checked yet.");

    if (waitsForRebuild(pull))
        return qsTr("Your flake.lock has it. Your next rebuild brings it.");

    if (pull.note)
        return noteText(pull);

    if (pull.state === "open")
        return qsTr("Open, not merged yet.");

    return missing.step === "lock" ? qsTr("Your next update of %1 brings it.").arg(pull.input) : qsTr("Merged. Waiting for %1.").arg(missing.branch);
}
