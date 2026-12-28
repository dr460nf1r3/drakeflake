.pragma library

function page(test) {
    return test.app.pageStack.items[0];
}

function model(test) {
    return test.app.upgradeModel;
}

// Home Manager gained this option after the version the fixture is locked to.
function checkAdded(test) {
    const added = model(test).new_options;
    const askpass = added.find(row => row.option === "home-manager.users.alice.services.ssh-agent.askpassword.enable");
    test.check(askpass && askpass.reason === "used" && askpass.by === "services.ssh-agent", "new options: " + JSON.stringify(added));
}

function beforeUpdate(test) {
    const skip = () => test.app.systemModel.home_users.length === 0;

    return [
        {
            name: "new options of the newest inputs (Home Manager flake only)",
            skip: skip,
            run: () => {
                test.app.showSection("upgrade");
                model(test).check("newest");
            },
            timeout: 240000,
            until: () => !model(test).checking,
            then: () => {
                test.check(model(test).error === "", "the check failed: " + model(test).error);
                test.check(model(test).new_options_state === "found", "state: " + model(test).new_options_state + " " + model(test).new_options_error);
                checkAdded(test);
                test.findChild(page(test), "upgradeList").positionViewAtEnd();
            },
            delay: 600
        },
        {
            name: "screenshot new options",
            skip: skip,
            run: () => test.shot("09e-upgrade-newest")
        }
    ];
}

function steps(test) {
    const isHome = () => test.app.systemModel.home_users.length > 0;

    return [
        {
            name: "upgrade assistant before a check",
            run: () => test.app.showSection("upgrade"),
            then: () => {
                test.check(!model(test).checking && model(test).basis === (isHome() ? "newest" : ""), "a check started by itself");
                test.check(isHome() || test.findChild(page(test), "upgradePlaceholder").visible, "no explanation before the first check");
            },
            delay: 500
        },
        {
            name: "check with the current inputs",
            run: () => model(test).check("current"),
            timeout: 120000,
            until: () => !model(test).checking,
            then: () => {
                const rows = model(test).rows;
                test.check(model(test).error === "", "the check failed: " + model(test).error);

                const added = model(test).new_options_state;
                test.check(added === (isHome() ? "found" : "nothing-older"), "new options: " + added + " " + model(test).new_options_error);

                if (!isHome()) {
                    test.check(rows.length === 0, "rows: " + JSON.stringify(rows));
                    test.check(test.findChild(page(test), "upgradePlaceholder").visible, "no word that nothing has to change");
                    return;
                }

                checkAdded(test);

                const layout = rows.find(row => row.option === "services.xserver.layout");
                test.check(layout && layout.to === "services.xserver.xkb.layout" && layout.kind === "renamed", "layout: " + JSON.stringify(rows));
                test.check(layout.places[0].local && layout.places[0].display === "configuration.nix" && layout.places[0].line > 1, "place: " + JSON.stringify(layout.places));
                test.check(rows.some(row => row.option === "home-manager.users.alice.programs.oldGit"), "the option of alice is missing: " + JSON.stringify(rows));
            },
            delay: 600
        },
        {
            name: "screenshot upgrade assistant",
            run: () => test.shot("09o-upgrade")
        },
        {
            name: "another choice hides the result until the next check",
            run: () => test.findChild(page(test), "upgradeBasis").picked("newest"),
            then: () => {
                test.check(test.findChild(page(test), "upgradePlaceholder").visible && test.findChild(page(test), "upgradeList").count === 0, "the old result stands under the new choice");
                test.shot("09o-upgrade-other-choice");
            },
            delay: 600
        },
        {
            name: "the checked choice shows its result again",
            run: () => test.findChild(page(test), "upgradeBasis").picked("current"),
            delay: 600
        },
        {
            name: "the new name opens",
            skip: () => !isHome(),
            run: () => page(test).openOption("services.xserver.xkb.layout"),
            then: () => {
                const top = test.app.pageStack.items[test.app.pageStack.depth - 1];
                test.check(top.isOptionDetails && top.optionName === "services.xserver.xkb.layout", "the new option is not shown");
            },
            delay: 500
        }
    ];
}
