.pragma library

function page(test) {
    return test.app.pageStack.currentItem;
}

function changes(test) {
    return test.app.changeModel;
}

function choosePlace(test, value) {
    test.findChild(page(test), "packageScopeBox").picked(value);
}

function notice(test) {
    return test.findChild(page(test), "policyNotice");
}

function steps(test) {
    return [].concat(users(test), exceptions(test), modules(test));
}

function users(test) {
    const packages = () => test.app.packageModel;
    const place = () => packages().users[0].place;

    return [
        {
            name: "the users of the system are read",
            run: () => {
                test.stagedBefore = changes(test).count;
                test.app.showPackage("figlet");
            },
            timeout: 300000,
            until: () => packages().users.length > 0 && packages().details("figlet").state === "ready",
            then: () => {
                const expected = test.app.systemModel.home_users.length > 0 ? "home:alice" : "user:test";
                test.check(place() === expected, "the first user is " + place());
            }
        },
        {
            name: "a package is added for one user",
            run: () => {
                choosePlace(test, place());
                test.findChild(page(test), "addPackage").here.trigger();
                test.check(page(test).pkgState === "add" && changes(test).package_state("figlet") === "", "figlet is not staged for the user only");
                const text = changes(test).preview();
                const line = place() === "home:alice" ? "home-manager.users.alice.home.packages" : "users.users.test.packages";
                test.check(text.includes(line) && text.includes("figlet"), "the preview misses " + line + ":\n" + text);
            },
            delay: 800
        },
        {
            name: "screenshot package for a user",
            run: () => test.shot("09i-package-user")
        },
        {
            name: "a package for a user cannot be customised",
            run: () => {
                const tabs = test.findChild(page(test), "packageTabs");
                const reason = test.findChild(page(test), "customiseRefusal");
                test.check(!reason.visible, "a reason is shown on another tab");
                tabs.picked("customise");
                test.check(reason.visible && reason.text.includes("whole system"), "the reason is: " + reason.text);
                test.check(!page(test).customising.isOpen, "the arguments are read all the same");
                tabs.picked("about");
            }
        },
        {
            name: "it moves to the system in one click",
            run: () => {
                choosePlace(test, "");
                test.findChild(page(test), "movePackage").clicked();
                test.check(changes(test).package_state("figlet") === "add", "figlet did not reach the system");
                test.check(changes(test).count === test.stagedBefore + 1, "figlet is still staged for the user");
                test.findChild(page(test), "undoPackage").clicked();
                test.check(changes(test).count === test.stagedBefore, "figlet is still staged");
            }
        }
    ];
}

function exceptions(test) {
    const packages = () => test.app.packageModel;

    return [
        {
            name: "an unfree package is noticed",
            run: () => {
                test.app.showPackage("steam");
                choosePlace(test, "");
                test.findChild(page(test), "addPackage").here.trigger();
            },
            timeout: 300000,
            until: () => packages().problems("steam").length > 0,
            then: () => {
                const problem = packages().problems("steam")[0];
                test.check(problem.kind === "unfree" && !problem.byHand, "steam: " + JSON.stringify(problem));
                test.check(notice(test).visible, "no notice about the unfree package");
                notice(test).actions[0].trigger();
            },
            delay: 800
        },
        {
            name: "screenshot unfree package",
            run: () => {
                test.check(test.findChild(notice(test).dialog.contentItem, "policyChoice").visible, "no choice between one and all unfree packages");
                test.shot("09i-package-unfree");
            },
            delay: 400
        },
        {
            name: "only this package is allowed",
            run: () => {
                notice(test).dialog.stage();
                test.check(!notice(test).visible, "the notice stays after the exception");
                const text = changes(test).preview();
                test.check(text.includes("allowUnfreeP") && text.includes("\"steam\" \"steam-unwrapped\""), "the preview misses the exception:\n" + text);
                test.app.showSection("changes");
            },
            delay: 800
        },
        {
            name: "screenshot the exception on the Changes page",
            run: () => test.shot("09i-changes-unfree"),
            delay: 400
        },
        {
            name: "an insecure package shows its known problems",
            run: () => {
                changes(test).unstage("allow:steam");
                changes(test).unstage("allow:steam-unwrapped");
                changes(test).unstage("package:steam");
                test.app.showPackage("olm");
                choosePlace(test, "");
                test.findChild(page(test), "addPackage").here.trigger();
            },
            timeout: 300000,
            until: () => packages().problems("olm").length > 0,
            then: () => {
                notice(test).actions[0].trigger();
                const list = test.findChild(notice(test).dialog.contentItem, "policyVulnerabilities");
                test.check(list.text.length > 0 && test.shownAsPlainText(list), "no known problems of olm");
            },
            delay: 800
        },
        {
            name: "screenshot insecure package",
            run: () => test.shot("09i-package-insecure"),
            delay: 400
        },
        {
            name: "nothing is allowed without a choice",
            run: () => {
                notice(test).dialog.close();
                changes(test).unstage("package:olm");
                test.check(changes(test).count === test.stagedBefore, "something is left of the insecure package");
                test.check(!notice(test).visible, "the notice stays without the package");
            }
        }
    ];
}

function modules(test) {
    const hint = () => test.findChild(page(test), "moduleHint");

    return [
        {
            name: "a package with a module",
            run: () => {
                test.app.showPackage("steam");
                choosePlace(test, "");
                test.findChild(page(test), "addPackage").here.trigger();
                test.check(hint().visible && hint().name === "programs.steam.enable", "the module of steam is not offered: " + hint().name);
            },
            delay: 800
        },
        {
            name: "screenshot the module of a package",
            run: () => test.shot("09i-package-module"),
            delay: 400
        },
        {
            name: "the module takes the place of the package",
            run: () => {
                hint().useModule();
                test.check(page(test).stageError === "", "the module was refused: " + page(test).stageError);
                test.check(changes(test).setting("programs.steam.enable", "").input === "true", "the module is not staged");
                test.check(changes(test).package_state("steam") === "", "the package is still staged");
                changes(test).unstage("option:programs.steam.enable");
                test.check(changes(test).count === test.stagedBefore, "something is left of the module");
            }
        },
        {
            name: "a package without a module",
            run: () => {
                test.app.showPackage("figlet");
                test.check(!hint().visible, "figlet has a module: " + hint().name);
                test.app.showSection("options");
            }
        }
    ];
}
