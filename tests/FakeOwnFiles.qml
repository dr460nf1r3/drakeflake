import QtQuick

FakeModel {
    id: fake

    property var calls: []
    property var view: fake.state({})

    function state(changed: var): var {
        return Object.assign({
            option: "",
            places: {},
            entries: {},
            written: [],
            listing: false,
            targets: [],
            targetsError: "",
            planning: false,
            plan: [],
            notes: [],
            moves: false,
            error: "",
            adoption: null,
            outcome: {
                state: "",
                option: "",
                detail: ""
            },
            lists: {
                looking: false,
                places: [],
                elsewhere: [],
                error: ""
            }
        }, changed);
    }

    function reset(): void {
        fake.calls = [];
        fake.view = fake.state({});
    }

    function settle(outcome: string): void {
        fake.view = fake.state({
            outcome: {
                state: outcome,
                option: "<b>a.b</b>",
                detail: "<i>no</i>"
            }
        });
    }

    function look_at(option: string, type: string, files: var): void {
        fake.calls.push(["look_at", option, type, files]);
    }

    function look_at_entries(key: string, entries: var): void {
        fake.calls.push(["look_at_entries", key, entries]);
    }

    function plan_entry(action: string, entry: var): void {
        fake.calls.push(["plan_entry", action, entry]);
    }

    function list_targets(option: string): void {
        fake.calls.push(["list_targets", option]);
    }

    function plan_change(option: string, type: string, file: string, input: string): void {
        fake.calls.push(["plan_change", option, type, file, input]);
    }

    function plan_move(option: string, file: string): void {
        fake.calls.push(["plan_move", option, file]);
    }

    function list_places(setting: var): void {
        fake.calls.push(["list_places", setting]);
    }

    function plan_adoption(): void {
        fake.calls.push(["plan_adoption"]);
    }

    function plan_renames(renamings: var): void {
        fake.calls.push(["plan_renames", renamings]);
    }

    function plan_removal(option: string, file: string): void {
        fake.calls.push(["plan_removal", option, file]);
    }

    function plan_expression(option: string, file: string, text: string): void {
        fake.calls.push(["plan_expression", option, file, text]);
    }

    function look_for_lists(attr: string, places: var, add: bool): void {
        fake.calls.push(["look_for_lists", attr, places, add]);
    }

    function plan_list(option: string, file: string): void {
        fake.calls.push(["plan_list", option, file]);
    }

    function apply_plan(): void {
        fake.calls.push(["apply_plan"]);
    }

    function undo(): void {
        fake.calls.push(["undo"]);
    }

    function drop_plan(): void {
        fake.calls.push(["drop_plan"]);
    }

    function dismiss(): void {
        fake.calls.push(["dismiss"]);
    }

    of: "OwnFilesModel"
    helpers: ["calls", "state", "reset", "settle"]
}
