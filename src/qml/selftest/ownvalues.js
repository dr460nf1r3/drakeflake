.pragma library
.import "ownfiles.js" as OwnFiles

const label = "services.nextcloud.hostName";
const file = "values.nix";

function open(test, name, button, then) {
    return {
        name: name + ": " + button + " is offered at the place of the setting",
        run: () => test.app.showOption(label),
        timeout: 600000,
        until: () => {
            const found = test.valueSettled(label) ? test.findChild(OwnFiles.top(test), button) : null;
            return found !== null && found.visible && found.enabled;
        },
        then: then,
        delay: 600
    };
}

function edit(test) {
    test.findChild(OwnFiles.top(test), "editExpression").clicked();
}

function plan(test, name, from, to) {
    return {
        name: name + ": the change is shown first",
        run: () => {
            const page = OwnFiles.top(test);
            test.check(page.editText.startsWith("lib.mkIf true (\n    # ") && page.editText.includes("\"" + from + "\""), "text: " + page.editText);
            page.editText = page.editText.replace("\"" + from + "\"", "\"" + to + "\"");
            OwnFiles.trigger(test, "showOwnExpression");
        },
        timeout: 120000,
        until: () => OwnFiles.planned(test),
        then: () => {
            const diff = OwnFiles.diffOf(test, file);
            test.check(OwnFiles.own(test).plan.length === 1 && diff.includes("-    \"" + from + "\"") && diff.includes("+    \"" + to + "\""), "plan: " + JSON.stringify(OwnFiles.own(test).plan) + OwnFiles.own(test).error);
            test.check(OwnFiles.own(test).notes.join().includes("checked after the write"), "notes: " + OwnFiles.own(test).notes.join());
        },
        delay: 500
    };
}

function expression(test) {
    return [
        open(test, "own expression", "editExpression", () => {
            test.check(!test.findChild(OwnFiles.top(test), "changeInFile").visible, "a condition can be changed as a plain value");
        }),
        {
            name: "screenshot own expression place",
            run: () => test.shot("09v-own-places"),
            delay: 400
        },
        {
            name: "own expression: a syntax error is refused",
            run: () => {
                edit(test);
                const page = OwnFiles.top(test);
                const written = page.editText;
                const show = page.actions.find(each => each.objectName === "showOwnExpression");
                page.editText = "lib.mkIf (";
                test.check(page.problem !== "" && !show.enabled, "a syntax error can be written");
                page.editText = written;
                test.check(page.problem === "" && !show.enabled, "the same text can be written again");
            },
            delay: 600
        },
        {
            name: "screenshot own expression",
            run: () => test.shot("09w-own-expression"),
            delay: 400
        },
        plan(test, "own expression", "one", "two"),
        ...OwnFiles.write(test, "own expression", "09x-own-expression-review"),
        open(test, "own expression back", "editExpression", () => edit(test)),
        plan(test, "own expression back", "two", "one"),
        ...OwnFiles.write(test, "own expression back", "09y-own-expression-back")
    ];
}

function remove(test) {
    const outcome = () => OwnFiles.own(test).outcome;

    return [
        open(test, "own removal", "removeFromFile", () => test.findChild(OwnFiles.top(test), "removeFromFile").clicked()),
        {
            name: "own removal: the review says what is left",
            timeout: 120000,
            until: () => OwnFiles.planned(test),
            then: () => {
                test.check(OwnFiles.diffOf(test, file).includes("-  " + label + " = lib.mkIf true ("), "plan: " + JSON.stringify(OwnFiles.own(test).plan) + OwnFiles.own(test).error);
                test.check(OwnFiles.own(test).notes.join().includes("has no default"), "notes: " + OwnFiles.own(test).notes.join());
            },
            delay: 500
        },
        {
            name: "screenshot own removal",
            run: () => test.shot("09z-own-removal"),
            delay: 400
        },
        {
            name: "own removal: an option without a value is told",
            run: () => OwnFiles.trigger(test, "applyChanges"),
            timeout: 600000,
            until: () => !test.app.systemModel.running && !["", "writing", "checking"].includes(outcome().state),
            then: () => test.check(outcome().state === "broken" && outcome().option === label, "outcome: " + JSON.stringify(outcome())),
            delay: 500
        },
        {
            name: "screenshot own removal undo",
            run: () => test.shot("09za-own-removal-undo"),
            delay: 400
        },
        {
            name: "own removal: undo brings the setting back",
            run: () => test.findChild(OwnFiles.top(test), "ownOutcome").actions.find(action => action.objectName === "undoOwn").trigger(),
            timeout: 600000,
            until: () => !test.app.systemModel.running && ["undone", "failed"].includes(outcome().state),
            then: () => {
                test.check(outcome().state === "undone", "outcome: " + JSON.stringify(outcome()));
                OwnFiles.trigger(test, "closeReview");
            },
            delay: 500
        },
        open(test, "own removal undone", "editExpression", () => {
            test.check(OwnFiles.own(test).places[Object.keys(OwnFiles.own(test).places)[0]].expression.includes("\"one\""), "places: " + JSON.stringify(OwnFiles.own(test).places));
        })
    ];
}

function steps(test) {
    return expression(test).concat(remove(test));
}
