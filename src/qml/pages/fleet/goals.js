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

// The chosen option and what the model changes with it.
function withChoice(fleet, options, key, value) {
    const change = {};
    change[key] = value;
    return Object.assign({}, change, fleet.deploy_rules(options, change).implied);
}

function withName(names, name, on) {
    const others = names.filter(each => each !== name);
    return on ? others.concat([name]) : others;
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

// One line for a node of the plan: goal, where it builds, and the flags that differ from colmena's defaults.
function summary(entry) {
    const options = entry.options;
    if (entry.keys_only)
        return shortGoal(options.goal);
    const parts = [shortGoal(options.goal), builtOn(options.build_on_target, entry.hive)];
    for (const flag of nodeFlags()) {
        if (flag.off.length > 0 && options[flag.key] === false)
            parts.push(flag.off);
    }
    if (options.force_replace_unknown_profiles === true)
        parts.push(qsTr("replaces unknown profiles"));
    if (entry.reboots)
        parts.push(qsTr("reboots"));
    return parts.join(" · ");
}
