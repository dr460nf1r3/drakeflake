import QtQuick

FakeModel {
    id: fake

    property var calls: []
    property string refusal: ""
    readonly property string active: fake.targets.find(target => target.active).name
    property var targets: fake.like("targets", [
        {
            name: "Personal",
            flake: "/etc/nixos",
            host: "alpha",
            managed: "",
            tray: true,
            active: true
        },
        {
            name: "Servers",
            flake: "/srv/infra",
            host: "",
            managed: "",
            tray: false,
            active: false
        }
    ])

    signal open_requested(section: string, target: string)
    signal specialisation_requested(name: string)
    signal option_requested(name: string, user: string)
    signal package_requested(attr: string)

    function record(call: var): string {
        fake.calls = fake.calls.concat([call]);
        return fake.refusal;
    }

    function switch_to(name: string): string {
        return fake.record("switch " + name);
    }

    function suggest_name(flake: string): string {
        return flake.split("/").pop();
    }

    function add(fields: var): string {
        return fake.record(fields);
    }

    function edit(old: string, fields: var): string {
        return fake.record([old, fields]);
    }

    function remove(name: string): string {
        return fake.record("remove " + name);
    }

    function move_up(name: string): string {
        return fake.record("up " + name);
    }

    function move_down(name: string): string {
        return fake.record("down " + name);
    }

    function set_tray(name: string, enabled: bool): string {
        return fake.record("tray " + name + " " + enabled);
    }

    of: "TargetsModel"
    helpers: ["calls", "refusal", "record"]
}
