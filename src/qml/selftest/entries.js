.pragma library
.import "../main/kinds.js" as Kinds

function top(test) {
    return test.app.pageStack.items[test.app.pageStack.depth - 1];
}

function row(test, label) {
    return top(test).rows.find(entry => entry.label === label);
}

function open(test, name, options) {
    test.app.showOption(name, options);
    test.findChild(top(test), "editEntries").clicked();
}

function add(test, label) {
    const dialog = top(test).newEntryDialog;
    dialog.show();
    dialog.text = label;
    dialog.submit();
}

function field(test, path) {
    const page = top(test);
    return test.findChild(page, "fieldList").itemAtIndex(page.shown.findIndex(each => each.path === path));
}

function steps(test) {
    const changes = () => test.app.changeModel;
    const read = () => top(test).isEntries === true && top(test).evaluated.state === Kinds.valueReady;
    const user = () => test.app.systemModel.home_users.length > 0 ? "alice" : "test";
    let before = 0;

    return [
        {
            name: "entries: a template leads to the users",
            timeout: 600000,
            until: () => test.app.optionModel.size > 0 && test.app.optionModel.values_ready,
            then: () => {
                before = changes().count;
                test.app.showSection("options");
                open(test, "users.users.<name>.shell");
            }
        },
        {
            name: "entries: the user of the flake shows with its file",
            timeout: 300000,
            until: read,
            then: () => {
                test.check(row(test, user())?.locations.length > 0, "no file for " + user() + ": " + JSON.stringify(top(test).rows));
                test.check(row(test, "root") !== undefined && !top(test).shown.some(entry => entry.label === "root"), "root is missing or not hidden");
            },
            delay: 500
        },
        {
            name: "screenshot entries",
            run: () => test.shot("17-entries")
        },
        {
            name: "entries: a name in use is refused",
            run: () => {
                add(test, "root");
                test.check(top(test).isEntries === true && top(test).newEntryDialog.exists, "root could be added twice");
                top(test).newEntryDialog.close();
            },
            delay: 500
        },
        {
            name: "entries: add a user",
            run: () => add(test, "bob"),
            until: () => top(test).isEntryForm === true && field(test, "description") !== null,
            then: () => {
                test.check(top(test).drafts.length === 1 && top(test).drafts[0].name === "users.users.bob.isNormalUser", "preset: " + JSON.stringify(top(test).drafts));
                test.findChild(field(test, "description"), "fieldEditor").edited("Bob");
            },
            delay: 800
        },
        {
            name: "screenshot entry form",
            run: () => test.shot("17b-entry-form")
        },
        {
            name: "entries: stage the user",
            run: () => {
                test.findChild(top(test), "stageEntry").clicked();
                test.check(changes().count === before + 2, "staged " + (changes().count - before) + " options");
            },
            timeout: 300000,
            until: () => changes().checks_pending === 0,
            then: () => {
                test.check(changes().check_status("users.users.bob.description") === Kinds.checkOk, "description: " + changes().check_message("users.users.bob.description"));
                test.check(changes().preview().includes("users.users.bob"), "bob is not in the preview");
            }
        },
        {
            name: "entries: remove the staged user",
            run: () => test.app.pageStack.pop(),
            delay: 500
        },
        {
            name: "entries: the staged user is gone",
            run: () => {
                test.check(row(test, "bob")?.staged === true, "bob is not listed as staged");
                changes().remove_entry("users.users.bob");
                test.check(changes().count === before && row(test, "bob") === undefined, "bob is still there");
                open(test, "fileSystems");
            },
            timeout: 300000,
            until: read,
            then: () => add(test, "/mnt/data"),
            delay: 500
        },
        {
            name: "entries: a file system waits for its device and type",
            run: () => {
                const missing = top(test).missing.map(each => each.path).join();
                test.check(missing === "device,fsType", "missing: " + missing);
                test.check(!test.findChild(top(test), "stageEntry").enabled, "an incomplete file system can be staged");
                test.shot("17c-entry-missing");
            },
            delay: 500
        },
        {
            name: "entries: the search completes a real name",
            run: () => {
                test.app.showSection("options");
                test.app.optionModel.search("users.users.bob.she");
                test.check(test.app.optionModel.top("users.users.bob.she", 1).rows[0].name === "users.users.bob.shell", "the search does not offer the name");
                test.app.showOption("users.users.bob.shell");
                test.check(top(test).editable, "the option of bob cannot be set");
                test.app.optionModel.search("");
            },
            delay: 500
        },
        {
            name: "entries: Home Manager",
            skip: () => test.app.systemModel.home_users.length === 0,
            timeout: 600000,
            until: () => test.app.homeModel.size > 0,
            then: () => {
                test.app.showSection("home");
                open(test, "home-manager.users.alice.accounts.email.accounts", test.app.homeModel);
            }
        },
        {
            name: "entries: Home Manager accounts are read",
            skip: () => test.app.systemModel.home_users.length === 0,
            timeout: 300000,
            until: read,
            then: () => {
                test.check(top(test).rows.length === 0, "accounts: " + JSON.stringify(top(test).rows));
                test.shot("17d-entries-home");
            },
            delay: 500
        },
        {
            name: "entries: the users open again",
            run: () => {
                test.app.showSection("options");
                open(test, "users.users.<name>.shell");
            },
            timeout: 300000,
            until: read,
            delay: 500
        },
        {
            name: "entries: the name of another user",
            run: () => {
                top(test).newEntryDialog.show();
                top(test).newEntryDialog.text = "carol";
            },
            delay: 600
        },
        {
            // Quitting with open fields once filled the log with errors.
            name: "entries: a form stays open until the window closes",
            run: () => top(test).newEntryDialog.submit(),
            until: () => top(test).isEntryForm === true && field(test, "description") !== null,
            delay: 500
        }
    ];
}
