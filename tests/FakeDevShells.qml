import QtQuick

FakeModel {
    id: fake

    property var given: ({})
    property var view: fake.like("view", Object.assign({
        folders: [
            {
                path: "/work/tool",
                loaded: false
            }
        ],
        folder: "/work/tool",
        contents: "empty",
        repository: false,
        envrc: null,
        direnv: true,
        templates: [
            {
                name: "empty",
                packages: []
            },
            {
                name: "go",
                packages: ["go", "gopls"]
            }
        ],
        outcome: {
            state: "",
            detail: "",
            direnv: ""
        }
    }, fake.given))
    property var calls: []

    function note(call: var): void {
        fake.calls = fake.calls.concat([call]);
    }

    function load(): void {
        fake.note(["load"]);
    }

    function choose(folder: string): void {
        fake.note(["choose", folder]);
    }

    function add(folder: string): string {
        fake.note(["add", folder]);
        return "";
    }

    function forget(folder: string): void {
        fake.note(["forget", folder]);
    }

    function read(): void {
        fake.note(["read"]);
    }

    function open_shell(name: string): string {
        fake.note(["open", name]);
        return "no <b>terminal</b>";
    }

    function plan_new(choice: var): void {
        fake.note(["new", choice]);
    }

    function plan_package(shell: string, attr: string, add: bool): void {
        fake.note(["package", shell, attr, add]);
    }

    function lines(template: string, packages: var): string {
        return template + ":" + packages.join();
    }

    function apply_plan(): void {
        fake.note(["apply"]);
        fake.given = {};
    }

    function drop_plan(): void {
        fake.note(["drop"]);
    }

    function undo(): void {
        fake.note(["undo"]);
    }

    function dismiss(): void {
        fake.note(["dismiss"]);
    }

    of: "DevShellsModel"
    helpers: ["given", "calls", "note"]
}
