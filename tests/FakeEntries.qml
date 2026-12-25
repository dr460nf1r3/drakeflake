import QtQuick

import "../src/qml/main/helpers.js" as Helpers

// The window as the pages for entries see it, with users of which only bob is saved by the app.
QtObject {
    id: fake

    readonly property bool vibrancy: false
    readonly property string highlightTheme: ""
    readonly property var optionModel: fakeOptions
    readonly property var changeModel: fakeChanges
    readonly property var ownFilesModel: FakeOwnFiles {
    }
    readonly property var systemModel: QtObject {
        property var capabilities: ({
                specialisations: true
            })
    }
    property var pageStack: null
    property var unstagedDrafts: ({})
    property list<string> calls: []
    readonly property QtObject options: QtObject {
        id: fakeOptions

        property int revision: 0
        property string state: "ready"
        property string error: ""
        property var rows: [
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
        property var fields: [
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

        function entries(parentName: string): var {
            return {
                state: fakeOptions.state,
                error: fakeOptions.error,
                rows: fakeOptions.rows
            };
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
            return fakeOptions.fields.map(field => ({
                        name: entry + "." + field.path,
                        path: field.path,
                        group: field.group,
                        summary: "About " + field.path,
                        entries: field.entries === true,
                        preset: field.preset ?? ""
                    }));
        }

        function details(name: string): var {
            const field = fakeOptions.fields.find(each => name.endsWith("." + each.path));
            return field ? {
                name: name,
                type: field.kind,
                kind: field.kind,
                description: "All about " + field.path,
                default: "null",
                example: "\"x\"",
                userFiles: [],
                secretFile: field.secretFile ?? null,
                valueState: "unknown"
            } : {};
        }

        function request_value(name: string): void {
            fake.calls.push("evaluate " + name);
        }

        function open_in_editor(file: string, line: int): void {
            fake.calls.push("open " + file + ":" + line);
        }
    }
    readonly property QtObject changes: QtObject {
        id: fakeChanges

        property int revision: 0
        property bool hostScope: true
        property var staged: ({})
        property var asked: null
        // The host of each option that applies to one only.
        property var hosts: ({})
        property var rows: [
            {
                option: "users.users.bob",
                label: "bob",
                managed: true,
                staged: false,
                removed: false,
                risk: "none"
            }
        ]

        function entries(parentName: string): var {
            return fakeChanges.rows;
        }

        function entry_options(entry: string, specialisation: string): var {
            return Object.keys(fakeChanges.staged).filter(key => key.startsWith(specialisation + entry + ".")).map(key => key.slice(specialisation.length));
        }

        function host_scope_allowed(name: string): bool {
            return fakeChanges.hostScope;
        }

        function setting(name: string, specialisation: string): var {
            const input = fakeChanges.staged[specialisation + name];
            return {
                state: input === undefined ? "" : "set",
                input: input ?? "",
                settings: {
                    host: fakeChanges.hosts[name] ?? null
                },
                check: "",
                checkMessage: "",
                elsewhere: []
            };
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

        function priority_choices(type: string, input: string, mode: string): var {
            return {
                choices: ["override", "force"],
                implicit: "override"
            };
        }

        function specialisations(): var {
            return ["travel"];
        }
    }

    function storeDraft(key: string, draft: var): void {
        fake.unstagedDrafts = Helpers.withDraft({
            all: fake.unstagedDrafts
        }, "all", key, draft).all;
    }

    function docText(text: string): string {
        return text;
    }

    function createPage(component: Component, properties: var): var {
        const page = component.createObject(null, properties);
        fake.calls.push("page " + (properties.entry ?? properties.parentName));
        return page;
    }
}
