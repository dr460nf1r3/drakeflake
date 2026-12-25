.pragma library
.import "entries.js" as Entries
.import "ownfiles.js" as OwnFiles

const root = "fileSystems.\"/\"";

function listed(test, label) {
    const page = OwnFiles.top(test);
    return test.findChild(page, "entriesList").itemAtIndex(page.shown.findIndex(entry => entry.label === label));
}

function readyRow(test, label) {
    const page = OwnFiles.top(test);
    const row = page.isEntries === true && Entries.row(test, label) ? listed(test, label) : null;
    return row !== null && row.place !== null;
}

// Closing the page dismisses the outcome, and with it the way back.
function writeAndUndo(test, name, shot, written) {
    const outcome = () => OwnFiles.own(test).outcome;
    const settled = () => !test.app.systemModel.running && !["", "writing", "checking"].includes(outcome().state);

    return [
        {
            name: name + ": screenshot of the review",
            run: () => test.shot(shot),
            delay: 400
        },
        {
            name: name + ": the file is written and checked",
            run: () => OwnFiles.trigger(test, "applyChanges"),
            timeout: 600000,
            until: settled,
            then: () => {
                test.check(outcome().state === "done", "outcome: " + JSON.stringify(outcome()));
                written();
                test.app.ownFilesModel.undo();
            }
        },
        {
            name: name + ": the file is as it was",
            timeout: 600000,
            until: settled,
            then: () => {
                test.check(outcome().state === "undone", "outcome: " + JSON.stringify(outcome()));
                OwnFiles.trigger(test, "closeReview");
            },
            delay: 800
        }
    ];
}

function steps(test) {
    const hasHomes = () => test.app.systemModel.home_users.length > 0;
    const actions = () => test.findChild(OwnFiles.top(test), "ownActions");
    const removed = () => hasHomes() ? "/persist" : "/nix/.rw-store";
    const plan = () => "plan: " + JSON.stringify(OwnFiles.own(test).plan) + OwnFiles.own(test).error;

    return [
        {
            name: "own entries: the entries open with their files",
            run: () => {
                test.app.showSection("options");
                Entries.open(test, "fileSystems");
            },
            timeout: 600000,
            until: () => readyRow(test, "/"),
            then: () => {
                test.check(test.findChild(listed(test, "/"), "removeOwnEntry").enabled, "the entry cannot be removed: " + JSON.stringify(listed(test, "/").place));
                listed(test, "/").clicked();
            },
            delay: 600
        },
        {
            name: "own entries: type a value that is set, one that is not and one that is refused",
            timeout: 600000,
            until: () => OwnFiles.top(test).isEntryForm === true && Entries.field(test, "fsType") !== null && Entries.field(test, "fsType").ownPlace !== null,
            then: () => {
                const page = OwnFiles.top(test);
                test.check(Entries.field(test, "fsType").ownPlace.file === "configuration.nix", "place: " + JSON.stringify(actions().place));
                test.findChild(Entries.field(test, "fsType"), "fieldEditor").edited("xfs");
                page.edit(root + ".noCheck", {
                    text: "true"
                });
                page.edit(root + ".label", {
                    text: "\"root\"",
                    mode: "expression"
                });
                test.check(actions().writable.length === 2, "writable: " + JSON.stringify(actions().typed));
                test.check(test.findText(page, "writeRefusals", "label: ") !== null, "the refused value has no reason");
            },
            delay: 600
        },
        {
            name: "own entries: screenshot of the form",
            run: () => test.shot("09v-own-entry-form"),
            delay: 400
        },
        {
            name: "own entries: both values are in one change",
            run: () => {
                OwnFiles.top(test).drop(root + ".label");
                test.findChild(OwnFiles.top(test), "writeEntry").clicked();
            },
            timeout: 120000,
            until: () => OwnFiles.planned(test),
            then: () => {
                const diff = OwnFiles.diffOf(test, "configuration.nix");
                test.check(OwnFiles.own(test).plan.length === 1 && diff.includes("+    fsType = \"xfs\";") && diff.includes("+    noCheck = true;"), plan());
            },
            delay: 500
        },
        ...writeAndUndo(test, "own entries", "09w-own-entry-review", () => {
            const form = test.app.pageStack.items[test.app.pageStack.depth - 2];
            test.check(form.drafts.length === 0, "written values stay typed: " + JSON.stringify(form.drafts));
        }),
        {
            name: "own entries: back to the list",
            run: () => test.app.pageStack.pop(),
            timeout: 600000,
            until: () => readyRow(test, removed()),
            then: () => test.findChild(listed(test, removed()), "removeOwnEntry").clicked()
        },
        {
            name: "own entries: a removal warns first",
            timeout: 10000,
            until: () => OwnFiles.top(test).removeOwnDialog.opened,
            then: () => test.shot("09x-own-entry-warning"),
            delay: 400
        },
        {
            name: "own entries: the removal is shown",
            run: () => OwnFiles.top(test).removeOwnDialog.customFooterActions[0].trigger(),
            timeout: 120000,
            until: () => OwnFiles.planned(test),
            then: () => test.check(OwnFiles.diffOf(test, "configuration.nix").includes("-  fileSystems.\"" + removed() + "\" = {"), plan()),
            delay: 500
        },
        // Impermanence needs the file system of the other flake.
        ...writeAndUndo(test, "own entries removal", "09y-own-entry-removal", () => {}).map(step => Object.assign(step, {
                skip: hasHomes
            })),
        {
            name: "own entries: an entry of flake.nix has to stay",
            skip: () => !hasHomes(),
            run: () => {
                OwnFiles.trigger(test, "closeReview");
                Entries.open(test, "users.users.<name>.shell");
            },
            timeout: 600000,
            until: () => readyRow(test, "alice"),
            then: () => {
                const row = listed(test, "alice");
                test.check(!test.findChild(row, "removeOwnEntry").enabled && test.findText(row, "entryOwnHint", "flake.nix: ") !== null, "alice can be removed: " + JSON.stringify(row.place));
                test.shot("09z-own-entry-refused");
            },
            delay: 400
        }
    ];
}
