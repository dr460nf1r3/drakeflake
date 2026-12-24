.pragma library

function goals() {
    return [
        {
            value: "switch",
            label: qsTr("Switch: activate now and at boot"),
            short: qsTr("switch")
        },
        {
            value: "boot",
            label: qsTr("Boot: activate at the next boot"),
            short: qsTr("boot")
        },
        {
            value: "test",
            label: qsTr("Test: activate now, not at boot"),
            short: qsTr("test")
        },
        {
            value: "dry_activate",
            label: qsTr("Dry activate: show what would change"),
            short: qsTr("dry activate")
        },
        {
            value: "push",
            label: qsTr("Push: copy the system to the node"),
            short: qsTr("push")
        },
        {
            value: "build",
            label: qsTr("Build: build the system only"),
            short: qsTr("build")
        },
        {
            value: "upload_keys",
            label: qsTr("Upload keys: only the keys, no new system"),
            short: qsTr("upload keys")
        }
    ];
}

// colmena reboots into the new system only after these goals. After any other it would undo the
// deploy or reboot for nothing.
function survivesReboot(goal) {
    return goal === "switch" || goal === "boot";
}

// The options a choice changes. Turning the reboot on moves a goal it would undo to boot, as
// colmena does for `--reboot` without a goal, and such a goal turns the reboot off again.
function withChoice(options, key, value) {
    const next = {};
    next[key] = value;
    if (key === "reboot" && value === true && !survivesReboot(options.goal || "switch"))
        next.goal = "boot";
    if (key === "goal" && !survivesReboot(value) && options.reboot === true)
        next.reboot = false;
    return next;
}

function withName(names, name, on) {
    const others = names.filter(each => each !== name);
    return on ? others.concat([name]) : others;
}

// Keys only builds nothing and always uploads the keys, so the other per-node choices do not apply.
function keysOnly(goal) {
    return goal === "upload_keys";
}

function shortGoal(value) {
    const goal = goals().find(each => each.value === value);
    return goal ? goal.short : value;
}

// `hive` is what the hive sets for the node: true builds it on the node.
function places(hive) {
    return [
        {
            value: "hive",
            label: hive ? qsTr("As the node sets it (the node)") : qsTr("As the node sets it (this machine)")
        },
        {
            value: "never",
            label: qsTr("This machine")
        },
        {
            value: "always",
            label: qsTr("The node")
        }
    ];
}

function builtOn(place, hive) {
    if (place === "always" || (place === "hive" && hive))
        return qsTr("built on the node");
    return qsTr("built here");
}

function nodeFlags() {
    return [
        {
            key: "upload_keys",
            text: qsTr("Upload keys"),
            off: qsTr("no keys")
        },
        {
            key: "reboot",
            text: qsTr("Reboot after the deploy"),
            off: ""
        },
        {
            key: "substitute",
            text: qsTr("Use substitutes on the node"),
            off: qsTr("no substitutes")
        },
        {
            key: "gzip",
            text: qsTr("Compress the copy"),
            off: qsTr("no compression")
        },
        {
            key: "force_replace_unknown_profiles",
            text: qsTr("Replace unknown profiles"),
            off: ""
        }
    ];
}

// One line for a node: goal, where it builds, and the flags that differ from colmena's defaults.
function summary(options, hive) {
    if (keysOnly(options.goal))
        return shortGoal(options.goal);
    const parts = [shortGoal(options.goal), builtOn(options.build_on_target, hive)];
    for (const flag of nodeFlags()) {
        if (flag.off.length > 0 && options[flag.key] === false)
            parts.push(flag.off);
    }
    if (options.force_replace_unknown_profiles === true)
        parts.push(qsTr("replaces unknown profiles"));
    if (options.reboot === true && survivesReboot(options.goal))
        parts.push(qsTr("reboots"));
    return parts.join(" · ");
}
