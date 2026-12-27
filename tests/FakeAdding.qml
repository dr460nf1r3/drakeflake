import QtQuick

// The adding part of the inputs model.
FakeModel {
    id: fake

    property var calls: []
    property var adding: fake.state({})

    function state(properties: var): var {
        return Object.assign({
            running: false,
            offer: null,
            plan: null,
            flake_file: "/flake/flake.nix",
            done: false,
            error: "",
            lines: "",
            used: []
        }, properties);
    }

    function offer(properties: var): var {
        return Object.assign({
            reference: "github:Mic92/sops-nix",
            name: "sops-nix",
            description: "Integrates <b>sops</b> into nixos",
            last_modified: 1577836800,
            inputs: ["nixpkgs", "systems"],
            follows: ["nixpkgs"],
            outputs: [
                {
                    kind: "nixosModules",
                    names: ["default", "sops"]
                },
                {
                    kind: "darwinModules",
                    names: ["mac"]
                },
                {
                    kind: "homeManagerModules",
                    names: ["sops"]
                },
                {
                    kind: "homeModules",
                    names: ["sops"]
                },
                {
                    kind: "overlays",
                    names: ["default"]
                }
            ],
            unread: []
        }, properties);
    }

    function record(call: string): void {
        fake.calls = fake.calls.concat([call]);
    }

    function look_up_flake(reference: string): void {
        fake.record("read " + reference);
    }

    function plan_input(chosen: var): void {
        fake.record("plan " + JSON.stringify(chosen));
    }

    function plan_input_removal(name: string): void {
        fake.record("remove " + name);
    }

    function change_inputs(): void {
        fake.record("write");
    }

    function drop_input_plan(): void {
        fake.record("drop");
    }

    function stop_adding(): void {
        fake.record("stop");
    }

    of: "InputsModel"
    helpers: ["calls", "state", "offer", "record"]
}
