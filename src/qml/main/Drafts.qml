pragma ComponentBehavior: Bound

import QtQuick

import "helpers.js" as Helpers

// What was typed and is not staged. A draft is replaced and never changed, so a key press reaches only the bindings of its own field.
QtObject {
    id: drafts

    required property var changes
    // Each target keeps its own, so what was typed is there again after a switch back.
    required property string target
    property var byTarget: ({})
    readonly property var byKey: drafts.byTarget[drafts.target] ?? {}
    readonly property var all: Object.values(drafts.byKey)

    function of(name: string, specialisation: string): var {
        return drafts.byKey[Helpers.changeKey("option", name, specialisation)] ?? null;
    }

    // In every scope, with those of the entries inside it.
    function below(entry: string): var {
        return drafts.all.filter(draft => draft.name === entry || draft.name.startsWith(entry + "."));
    }

    // What the field starts with under one priority, and what others set. `current` is the evaluated value as text.
    function start(name: string, specialisation: string, info: var, current: string, priority: string): var {
        void drafts.changes.revision;

        return drafts.changes.field_start(name, specialisation, {
            type: info.type ?? "",
            priority: priority,
            current: current,
            default: info.default ?? null,
            defined: (info.userFiles ?? []).length > 0
        });
    }

    // Text that nobody typed follows the priority. Typed items stay, with the ones already set beside them once they replace those.
    function prioritised(shown: var, info: var, current: string, priority: string): var {
        const [from, to] = [shown.priority, priority].map(each => drafts.start(shown.name, shown.specialisation, info, current, each));
        const change = {
            priority: priority
        };

        if (shown.mode !== "typed")
            return change;

        if (shown.text === from.text)
            change.text = to.text;
        else if (from.adds !== to.adds && to.others.length > 0)
            change.text = drafts.withOthers(shown.text, to);

        return change;
    }

    function withOthers(text: string, start: var): string {
        const separator = start.byWords ? " " : "\n";
        const items = text.split(separator).filter(item => item.trim().length > 0);
        const own = items.filter(item => !start.others.includes(item));

        return (start.adds ? own : [...start.others, ...own]).join(separator);
    }

    // What a field shows before anything is typed.
    function saved(name: string, specialisation: string, info: var, current: string): var {
        void drafts.changes.revision;
        const setting = drafts.changes.setting(name, specialisation);

        return {
            name: name,
            specialisation: specialisation,
            text: setting.state === "set" || setting.state === "managed" ? setting.input : drafts.start(name, specialisation, info, current, "").text,
            mode: setting.settings.mode || "typed",
            priority: setting.settings.priority || "",
            host: setting.settings.host || ""
        };
    }

    // `shown` is the draft of the field, or what is saved. Text that is typed back to the saved one is still a draft.
    function edit(shown: var, change: var): void {
        const draft = Object.assign({}, shown, change);
        drafts.replace("", draft);
    }

    function drop(draft: var): void {
        drafts.replace(drafts.keyOf(draft), null);
    }

    // A scope that has a draft of its own keeps it, and this one stays where it is.
    function move(draft: var, specialisation: string, host: string): void {
        if (specialisation !== draft.specialisation && drafts.of(draft.name, specialisation))
            return;

        drafts.replace(drafts.keyOf(draft), Object.assign({}, draft, {
            specialisation: specialisation,
            host: host
        }));
    }

    // Returns why nothing was staged, or an empty text.
    function stage(draft: var, type: string): string {
        const error = drafts.changes.stage_setting(draft.name, type, draft.text, {
            mode: draft.mode,
            priority: draft.priority,
            host: draft.host,
            specialisation: draft.specialisation
        });

        if (error.length === 0)
            drafts.drop(draft);

        return error;
    }

    // Every problem is found first, so either all are staged or none. Returns the problems by name.
    function stageAll(chosen: var, typeOf: var): var {
        const problems = {};

        const note = (draft, error) => {
            if (error.length > 0)
                problems[draft.name] = error;
        };

        for (const draft of chosen)
            note(draft, drafts.changes.validate(typeOf(draft.name), draft.text, draft.mode));

        if (Object.keys(problems).length === 0)
            for (const draft of chosen)
                note(draft, drafts.stage(draft, typeOf(draft.name)));

        return problems;
    }

    // A file of the user has the value now. What was typed since then stays.
    function written(draft: var): void {
        const now = drafts.byKey[drafts.keyOf(draft)];

        // By field, since the copy that a page gets as a property has its keys in another order.
        if (now && Object.keys(now).every(key => now[key] === draft[key]))
            drafts.drop(draft);
    }

    function customised(attr: string): string {
        return drafts.byKey["customise:" + attr]?.customised ?? "";
    }

    function keepCustomised(attr: string, unstaged: string): void {
        const draft = {
            name: attr,
            specialisation: "",
            customised: unstaged
        };

        if (unstaged.length > 0)
            drafts.edit(draft, {});
        else
            drafts.drop(draft);
    }

    function keyOf(draft: var): string {
        return draft.customised === undefined ? Helpers.changeKey("option", draft.name, draft.specialisation) : "customise:" + draft.name;
    }

    // In one step, so no binding sees a draft in two places or in none.
    function replace(gone: string, draft: var): void {
        const next = Object.assign({}, drafts.byKey);
        delete next[gone];

        if (draft)
            next[drafts.keyOf(draft)] = draft;

        drafts.byTarget = Object.assign({}, drafts.byTarget, {
            [drafts.target]: next
        });
    }
}
