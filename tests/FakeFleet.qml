import QtQuick

// The deploy slots of fleetModel for the sheet tests. The plan mirrors the model's layers and
// groups nodes with equal options into one command line, as `apply_runs` does.
FakeModel {
    id: fake

    property bool deploying: false
    property bool loading: false
    property var nodes: []
    property int unsaved: 0
    property string refusal: ""
    property var calls: []
    property var remembers: []
    readonly property var noReview: ({
            running: false,
            command: "",
            outcome: "",
            nodes: []
        })
    property var review: fake.noReview
    // Changed in place, as the model's slots do not notify when their answer changes.
    readonly property var hive: ({
            names: ["alpha", "beta"]
        })
    // The plan command of each asked review.
    property var reviews: []
    property bool askedUnits: false
    property int cancels: 0
    // The per-node options of a flake that saved none, and the run-wide ones a test changes.
    readonly property var usual: ({
            goal: "switch",
            build_on_target: "hive",
            upload_keys: true,
            reboot: false,
            substitute: true,
            gzip: true,
            force_replace_unknown_profiles: false
        })
    property var defaults: ({})
    // What the model says about the goals and options, as a test sets it.
    readonly property var noAnswers: ({
            implied: {},
            keysOnly: false,
            keysOnlyNodes: [],
            rebooting: [],
            guarded: []
        })
    property var answers: fake.noAnswers
    // The per-node options remembered for this flake, by node name.
    property var remembered: ({})

    function answer(answers: var): void {
        fake.answers = Object.assign({}, fake.noAnswers, answers);
    }

    function deploy_rules(options: var, change: var): var {
        return fake.like("deploy_rules", {
            implied: fake.answers.implied,
            keys_only: fake.answers.keysOnly
        });
    }

    function deploy_defaults(): var {
        return fake.like("deploy_defaults", Object.assign({
            parallel: 10
        }, fake.usual, fake.defaults));
    }

    // The model's layers: the run-wide options, then the node's own from the sheet or remembered.
    function entryOf(name: string, options: var, edited: var): var {
        const base = {};
        for (const key in fake.usual)
            base[key] = options[key] ?? fake.usual[key];
        const saved = Object.assign({}, fake.remembered[name]);
        if (options.next_boot === true) {
            delete saved.goal;
            delete saved.reboot;
        }
        const own = name in edited ? (edited[name] || {}) : saved;
        const effective = Object.assign({}, base, own);
        const changed = {};
        for (const key in effective) {
            if (effective[key] !== base[key])
                changed[key] = effective[key];
        }
        return {
            name: name,
            options: effective,
            changed: changed,
            own: Object.keys(changed).length > 0,
            hive: name === "beta",
            reboots: fake.answers.rebooting.includes(name),
            keys_only: fake.answers.keysOnlyNodes.includes(name)
        };
    }

    function flagsOf(options: var): string {
        let flags = "";
        if (options.upload_keys === false)
            flags += " --no-keys";
        if (options.reboot === true)
            flags += " --reboot";
        if (options.gzip === false)
            flags += " --no-gzip";
        if (options.build_on_target === "never")
            flags += " --no-build-on-target";
        return flags;
    }

    function deploy_plan(names: var, options: var, edited: var): var {
        const nodes = names.length > 0 ? names.filter(name => name !== "gamma") : fake.hive.names;
        const extra = (options.nix_options || []).map(row => " --nix-option " + row.name + " " + row.value).join("");
        const bad = (options.nix_options || []).some(row => row.name.startsWith("-"));
        const entries = nodes.map(name => fake.entryOf(name, options, edited));
        const lines = [];
        for (const entry of entries) {
            const head = "colmena --color never apply --verbose" + extra + fake.flagsOf(entry.options) + " --on ";
            const goal = " " + entry.options.goal.replace("_", "-");
            const at = lines.findIndex(line => line.startsWith(head) && line.endsWith(goal));
            if (at >= 0)
                lines[at] = lines[at].replace(goal, "," + entry.name + goal);
            else
                lines.push(head + entry.name + goal);
        }
        return fake.like("deploy_plan", {
            nodes: nodes,
            node_options: entries,
            runs: lines.length,
            waves: fake.wavesOf(nodes, options),
            guarded: fake.answers.guarded,
            left_out: [
                {
                    name: "gamma",
                    reason: "this_machine"
                }
            ],
            command: bad ? "" : lines.join("\n"),
            error: bad ? "These deploy options cannot be used" : "",
            unsaved: fake.unsaved
        });
    }

    function wavesOf(nodes: var, options: var): var {
        const canary = options.canary || [];
        const others = nodes.filter(name => !canary.includes(name));
        const size = options.wave_size || nodes.length;
        const waves = [nodes.filter(name => canary.includes(name))];
        for (let at = 0; at < others.length; at += size)
            waves.push(others.slice(at, at + size));
        return waves.filter(wave => wave.length > 0);
    }

    function deploy(names: var, options: var, edited: var): string {
        fake.calls = fake.calls.concat([
            {
                names: names,
                goal: options.goal,
                nextBoot: options.next_boot,
                nodes: edited
            }
        ]);
        return fake.refusal;
    }

    function remember_deploy(names: var, options: var, edited: var): string {
        fake.remembers = fake.remembers.concat([
            {
                options: options,
                nodes: edited
            }
        ]);
        return "";
    }

    function review_deploy(names: var, options: var, edited: var, units: bool): string {
        fake.askedUnits = units;
        fake.reviews = fake.reviews.concat([fake.deploy_plan(names, options, edited).command]);
        if (fake.refusal.length > 0)
            return fake.refusal;
        fake.review = {
            running: true,
            command: fake.deploy_plan(names, options, edited).command,
            outcome: "",
            nodes: []
        };
        return "";
    }

    function cancel_review(): void {
        if (fake.review.running === true)
            fake.cancels += 1;
    }

    function clear_review(): void {
        if (fake.review.running !== true)
            fake.review = fake.noReview;
    }

    // The model's answer once the build and the comparison are over.
    function finishReview(nodes: var): void {
        fake.review = {
            running: false,
            command: fake.review.command,
            outcome: "succeeded",
            nodes: nodes
        };
    }

    function reset(): void {
        fake.hive.names = ["alpha", "beta"];
        fake.review = fake.noReview;
        fake.reviews = [];
        fake.cancels = 0;
        fake.deploying = false;
        fake.loading = false;
        fake.unsaved = 0;
        fake.refusal = "";
        fake.calls = [];
        fake.remembers = [];
        fake.remembered = {};
        fake.answers = fake.noAnswers;
        fake.defaults = {};
    }

    of: "FleetModel"
    helpers: ["unsaved", "refusal", "calls", "remembers", "noReview", "hive", "reviews", "askedUnits", "cancels", "defaults", "usual", "noAnswers", "answers", "remembered", "answer", "entryOf", "flagsOf", "wavesOf", "finishReview", "reset"]
}
