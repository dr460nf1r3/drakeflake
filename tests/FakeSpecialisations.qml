import QtQuick

// The change model as the scope pickers see it, with one value per scope.
FakeModel {
    id: fake

    property int revision: 0
    property var names: ["gaming"]
    property var values: ({
            "": "false",
            gaming: "true"
        })
    property var calls: []
    // The settings of an option that has other ones than the rest.
    property var scoped: ({})

    function specialisations(): var {
        return fake.like("specialisations", fake.names);
    }

    function check_specialisation(name: string): string {
        return /^[A-Za-z][A-Za-z0-9_-]*$/.test(name) ? "" : "refused <b>" + name;
    }

    function setting(name: string, specialisation: string): var {
        const input = fake.values[specialisation];
        return fake.like("setting", {
            state: input === undefined ? "" : "managed",
            input: input ?? "",
            settings: input === undefined ? {} : fake.scoped[name] ?? {
                mode: "typed",
                priority: "",
                host: ""
            },
            check: "",
            checkMessage: "",
            elsewhere: fake.names.filter(other => other !== specialisation)
        });
    }

    // An option with the text `false` has one item that another file sets.
    function field_start(name: string, specialisation: string, about: var): var {
        const adds = about.type.startsWith("list") && about.priority !== "force";
        const input = fake.values[specialisation];
        return fake.like("field_start", {
            text: adds ? "" : input ?? about.current,
            adds: adds,
            others: adds || about.priority === "force" ? ["wheel"] : [],
            byWords: false
        });
    }

    function stage_setting(name: string, type: string, input: string, settings: var): string {
        fake.calls = fake.calls.concat([[name, input, settings.specialisation, settings.priority]]);
        return "";
    }

    function stage_reset_in(name: string, specialisation: string): void {
        fake.calls = fake.calls.concat([["reset", name, specialisation]]);
    }

    function validate(type: string, input: string, mode: string): string {
        return "";
    }

    function own_refusal(typed: var): string {
        return "";
    }

    function priority_choices(type: string, input: string, mode: string, specialisation: string): var {
        return fake.like("priority_choices", type.startsWith("list") ? {
            choices: ["merge", "replace"],
            implicit: "merge"
        } : {
            choices: specialisation.length > 0 ? [] : ["override", "force"],
            implicit: "override"
        });
    }

    function host_scope_allowed(name: string): bool {
        return true;
    }

    of: "ChangeModel"
    helpers: ["names", "values", "calls", "scoped"]
}
