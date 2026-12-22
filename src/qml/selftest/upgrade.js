.pragma library

function page(test) {
    return test.app.pageStack.items[0];
}

function model(test) {
    return test.app.upgradeModel;
}

function steps(test) {
    const isHome = () => test.app.systemModel.home_users.length > 0;

    return [
        {
            name: "upgrade assistant before a check",
            run: () => test.app.showSection("upgrade"),
            then: () => {
                test.check(!model(test).checking && model(test).basis === "", "a check started by itself");
                test.check(test.findChild(page(test), "upgradePlaceholder").visible, "no explanation before the first check");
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

                if (!isHome()) {
                    test.check(rows.length === 0, "rows: " + JSON.stringify(rows));
                    test.check(test.findChild(page(test), "upgradePlaceholder").visible, "no word that nothing has to change");
                    return;
                }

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
