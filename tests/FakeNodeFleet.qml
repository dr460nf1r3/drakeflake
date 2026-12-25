import QtQuick

// The fleetModel of the node table tests. `row` builds a node row as the model sends it.
FakeModel {
    id: fake

    property bool available: true
    property bool loading: false
    property string problem: ""
    property string message: ""
    property string version: "0.6.0"
    property bool checking: false
    property bool comparing: false
    property string status_message: ""
    property string refusal: ""
    property bool deploying: false
    property string deploy_result: ""
    property var rollback: ({})
    property var bootstrap: ({})
    property var nodes: []
    property var checked: []
    property var log: ({})
    property var asked: []

    function row(name: string, uptime: var, extra: var): var {
        return Object.assign({
            name: name,
            target: "root@192.0.2.1" + name.length,
            tags: ["web"],
            system: "x86_64-linux",
            this_machine: false,
            deployable: true,
            checkable: true,
            reach: uptime === null ? "unchecked" : "online",
            uptime: uptime === null ? -1 : uptime,
            checked_at: 0,
            keys: [],
            disks: [],
            sort: {
                node: name,
                uptime: uptime
            }
        }, extra || {});
    }

    function reset(): void {
        fake.nodes = [fake.row("alpha", 300), fake.row("beta", 100), fake.row("gamma", null)];
        fake.loading = false;
        fake.deploying = false;
        fake.rollback = {};
        fake.bootstrap = {};
        fake.checked = [];
        fake.asked = [];
        fake.log = {};
        fake.checking = false;
        fake.status_message = "";
        fake.refusal = "";
    }

    function check_node(name: string): string {
        fake.checked = fake.checked.concat([name]);
        return fake.refusal;
    }

    function deploy_rules(options: var, change: var): var {
        return fake.like("deploy_rules", {});
    }

    function show_log(node: string, unit: string): string {
        fake.asked = fake.asked.concat([node + " " + unit]);
        return "";
    }

    function open_terminal(node: string): string {
        fake.asked = fake.asked.concat(["terminal " + node]);
        return node === "beta" ? "The target host, user or port of this node cannot be passed to ssh safely." : "";
    }

    function bootstrap_sheet(node: string): var {
        fake.asked = fake.asked.concat(["bootstrap " + node]);
        return fake.like("bootstrap_sheet", {
            node: node,
            host: "192.0.2.11",
            user: "root",
            port: 22,
            disks: ["/dev/vda"],
            flake: "/flake",
            options: {},
            hardware_path: ""
        });
    }

    function bootstrap_plan(sheet: var): var {
        return fake.like("bootstrap_plan", {
            command: "nixos-anywhere --copy-host-keys --flake '.#" + sheet.node + "' --target-host root@192.0.2.11",
            wipes: true,
            error: "",
            unsaved: 0
        });
    }

    of: "FleetModel"
    helpers: ["refusal", "checked", "asked", "row", "reset"]
}
