.pragma library

function page(test) {
    return test.app.pageStack.items[0];
}

function model(test) {
    return test.app.installedModel;
}

function list(test) {
    return test.findChild(page(test), "installedList");
}

function byHand(test) {
    return test.app.pageStack.items[test.app.pageStack.depth - 1];
}

function steps(test) {
    // A build sandbox runs no NixOS.
    const isMissing = () => model(test).error !== "";

    return [
        {
            name: "installed page",
            run: () => test.app.showSection("installed"),
            timeout: 60000,
            until: () => !model(test).loading,
            then: () => {
                test.log("installed: " + model(test).count + " paths, error: " + model(test).error);
                test.check(isMissing() === (list(test).count === 0), "rows and error do not fit together");
                test.check(test.findChild(page(test), "installedPlaceholder").visible === isMissing(), "placeholder");
            },
            delay: 500
        },
        {
            name: "a package names what brings it in",
            skip: isMissing,
            run: () => {
                page(test).searchFor("systemd");
                const row = page(test).found.rows.find(entry => entry.name === "systemd" && entry.output === "");
                page(test).openPath = row.path;
                const reasons = model(test).reasons(row.path);
                test.check(reasons.chains.length > 0, "nothing needs systemd");
                test.check(reasons.chains.every(entry => entry.chain[entry.chain.length - 1].startsWith("systemd-")), "a chain ends elsewhere: " + JSON.stringify(reasons.chains));
            },
            delay: 600
        },
        {
            name: "screenshot installed",
            run: () => test.shot("09m-installed")
        },
        {
            name: "a search without a match",
            skip: isMissing,
            run: () => page(test).searchFor("no-such-package-anywhere"),
            until: () => list(test).count === 0,
            then: () => test.check(test.findChild(page(test), "installedPlaceholder").visible, "no placeholder without a match"),
            delay: 300
        },
        {
            name: "the installed search is cleared",
            run: () => {
                page(test).searchFor("");
                page(test).openPath = "";
            }
        },
        {
            name: "a package installed by hand is announced",
            until: () => model(test).by_hand.length === 1,
            then: () => {
                const message = test.findChild(page(test), "installedByHand");
                test.check(message.visible, "nothing says that a package was installed by hand");
                message.actions[0].trigger();
            },
            delay: 600
        },
        {
            name: "a package installed by hand is staged",
            run: () => test.findChild(byHand(test), "byHandAdd").clicked(),
            until: () => test.app.changeModel.package_state("cowsay") === "add",
            then: () => test.check(test.findChild(byHand(test), "byHandState").visible, "the row does not say that it is staged"),
            delay: 400
        },
        {
            name: "screenshot installed by hand",
            run: () => test.shot("09m-by-hand")
        },
        {
            name: "a package leaves the profile",
            run: () => {
                test.app.changeModel.stage_package("cowsay", false);
                test.findChild(byHand(test), "byHandRemove").clicked();
            },
            timeout: 30000,
            until: () => !test.app.systemModel.running && model(test).by_hand.length === 0,
            then: () => {
                test.check(test.findChild(byHand(test), "byHandPlaceholder").visible, "no word that nothing is left");
                test.check(test.app.changeModel.package_state("cowsay") === "", "the package is still staged");
                test.app.showSection("installed");
            },
            delay: 400
        }
    ];
}
