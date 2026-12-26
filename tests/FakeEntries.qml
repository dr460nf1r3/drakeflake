import QtQuick

// The window as the pages for entries see it, with users of which only bob is saved by the app.
FakeApp {
    id: fake

    property list<string> calls: []
    readonly property var found: [
        {
            option: "users.users.alice",
            label: "alice",
            locations: [
                {
                    file: "/flake/users.nix",
                    line: 4,
                    display: "users.nix",
                    local: true
                }
            ]
        },
        {
            option: "users.users.root",
            label: "root",
            locations: []
        }
    ]
    readonly property var allFields: [
        {
            path: "uid",
            group: "required",
            kind: "string"
        },
        {
            path: "isNormalUser",
            group: "usual",
            kind: "bool",
            preset: "true"
        },
        {
            path: "password",
            group: "usual",
            kind: "string",
            secretFile: "hashedPasswordFile"
        },
        {
            path: "keys",
            group: "other",
            kind: "raw",
            entries: true
        }
    ]
    readonly property var saved: [
        {
            option: "users.users.bob",
            label: "bob",
            managed: true,
            staged: false,
            removed: false,
            risk: "none"
        }
    ]

    function reset(): void {
        Object.assign(fake.optionModel, {
            state: "ready",
            error: "",
            rows: fake.found,
            fields: fake.allFields
        });
        Object.assign(fake.changeModel, {
            hostScope: true,
            staged: {},
            asked: null,
            hosts: {},
            rows: fake.saved
        });
        fake.ownFilesModel.reset();
        fake.drafts.byTarget = {};
        fake.calls = [];
    }

    function createPage(component: Component, properties: var): var {
        const page = component.createObject(null, properties);
        fake.calls.push("page " + (properties.entry ?? properties.parentName));
        return page;
    }

    ownFilesModel: FakeOwnFiles {
    }
    systemModel: FakeModel {
        property var capabilities: like("capabilities", {
            specialisations: true
        })

        of: "SystemModel"
    }
    optionModel: FakeModel {
        id: fakeOptions

        property int revision: 0
        property string state: "ready"
        property string error: ""
        property var rows: fake.found
        property var fields: fake.allFields

        function entries(parentName: string): var {
            return fakeOptions.like("entries", {
                state: fakeOptions.state,
                error: fakeOptions.error,
                rows: fakeOptions.rows
            });
        }

        function request_entries(parentName: string): void {
            fake.calls.push("read " + parentName);
        }

        function entry_parent(name: string): string {
            return name.startsWith("users.users") ? "users.users" : "";
        }

        function entry_name(parentName: string, label: string): string {
            return parentName + "." + (/^[a-z]+$/.test(label) ? label : "\"" + label + "\"");
        }

        function entry_fields(entry: string, staged: var): var {
            return fakeOptions.like("entry_fields", fakeOptions.fields.map(field => ({
                        name: entry + "." + field.path,
                        path: field.path,
                        group: field.group,
                        summary: "About " + field.path,
                        entries: field.entries === true,
                        preset: field.preset ?? ""
                    })));
        }

        function details(name: string): var {
            const field = fakeOptions.fields.find(each => name.endsWith("." + each.path));
            return fakeOptions.like("details", field ? {
                name: name,
                type: field.kind,
                kind: field.kind,
                description: "All about " + field.path,
                default: "null",
                example: "\"x\"",
                userFiles: [],
                secretFile: field.secretFile ?? null,
                valueState: "unknown"
            } : {});
        }

        function request_value(name: string): void {
            fake.calls.push("evaluate " + name);
        }

        function open_in_editor(file: string, line: int): void {
            fake.calls.push("open " + file + ":" + line);
        }

        of: "OptionModel"
        helpers: ["state", "rows", "fields"]
    }
    changeModel: FakeModel {
        id: fakeChanges

        property int revision: 0
        property bool hostScope: true
        property var staged: ({})
        property var asked: null
        // The host of each option that applies to one only.
        property var hosts: ({})
        property var rows: fake.saved

        function entries(parentName: string): var {
            return fakeChanges.like("entries", fakeChanges.rows);
        }

        function entry_options(entry: string, specialisation: string): var {
            return fakeChanges.like("entry_options", Object.keys(fakeChanges.staged).filter(key => key.startsWith(specialisation + entry + ".")).map(key => key.slice(specialisation.length)));
        }

        function host_scope_allowed(name: string): bool {
            return fakeChanges.hostScope;
        }

        function setting(name: string, specialisation: string): var {
            const input = fakeChanges.staged[specialisation + name];
            return fakeChanges.like("setting", {
                state: input === undefined ? "" : "set",
                input: input ?? "",
                settings: {
                    host: fakeChanges.hosts[name] ?? ""
                },
                check: "",
                checkMessage: "",
                elsewhere: []
            });
        }

        function field_start(name: string, specialisation: string, about: var): var {
            return fakeChanges.like("field_start", {
                text: about.current,
                adds: false,
                others: []
            });
        }

        function stage_setting(name: string, type: string, input: string, settings: var): string {
            fake.calls.push(["stage", name, input, settings.specialisation, settings.host].join(" "));
            fakeChanges.staged[settings.specialisation + name] = input;
            fakeChanges.hosts[name] = settings.host;
            fakeChanges.revision += 1;
            return "";
        }

        function stage_entry(entry: string, host: string, specialisation: string): string {
            fake.calls.push("empty " + entry);
            return "";
        }

        function remove_entry(entry: string): void {
            fake.calls.push("remove " + entry);
        }

        function unstage_entry(entry: string): void {
            fake.calls.push("unstage " + entry);
        }

        function validate(type: string, input: string, mode: string): string {
            return input === "bad" && mode === "typed" ? "refused" : "";
        }

        function own_refusal(typed: var): string {
            fakeChanges.asked = typed;
            return typed.own?.refusal ?? typed.closed;
        }

        function priority_choices(type: string, input: string, mode: string, specialisation: string): var {
            return fakeChanges.like("priority_choices", {
                choices: ["override", "force"],
                implicit: "override"
            });
        }

        function specialisations(): var {
            return fakeChanges.like("specialisations", ["travel"]);
        }

        of: "ChangeModel"
        helpers: ["hostScope", "staged", "asked", "hosts", "rows"]
    }
}
