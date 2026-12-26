.pragma library

function steps(test) {
    return [
        {
            name: "missing flake reported",
            run: () => test.app.showSection("options"),
            until: () => test.app.systemModel.target_error.length > 0,
            timeout: 120000,
            then: () => {
                test.check(!test.app.systemModel.target_ready, "a missing flake is reported as ready");
                test.check(test.app.systemModel.target_error.indexOf("no-such-flake") >= 0, "the error does not name the missing folder: " + test.app.systemModel.target_error);

                const hint = test.findChild(test.app.sectionPages.options.flickable, "noSystem");
                test.check(hint !== null && hint.visible, "the Options page shows no placeholder for the missing flake");
                test.check(hint.explanation.indexOf("no-such-flake") >= 0, "the placeholder does not name the missing folder: " + hint.explanation);
            }
        },
        {
            name: "screenshot missing flake",
            run: () => test.shot("no-system"),
            delay: 800
        },
        {
            name: "every page of the flake offers the settings",
            run: () => {
                for (const name of ["tree", "configured", "home", "packages", "inputs"]) {
                    test.app.showSection(name);
                    const hint = test.findChild(test.app.pageStack.items[0], "noSystem");
                    test.check(hint !== null && hint.visible, name + " does not say that no system is loaded");
                    hint.helpfulAction.trigger();
                    test.check(test.app.section === "settings", name + " did not open the settings");
                }
                test.app.showSection("packages");
            },
            then: () => test.shot("no-system-packages"),
            delay: 800
        },
        {
            name: "the overview says that nothing is loaded",
            run: () => {
                test.app.showSection("overview");
                const hint = test.findChild(test.app.sectionPages.overview, "noSystem");
                test.check(hint !== null && hint.visible && hint.explanation.indexOf("no-such-flake") >= 0, "the Overview does not name the missing folder");
                test.shot("no-system-overview");
            },
            delay: 800
        },
        {
            name: "the hint opens the assistant",
            run: () => test.findChild(test.app.sectionPages.overview, "noSystemSetup").clicked(),
            until: () => test.app.setupOpen && test.app.setupItem !== null,
            then: () => test.app.setupItem.cancelled(),
            delay: 300
        },
        {
            name: "sections still open",
            run: () => {
                test.app.showSection("settings");
                test.check(test.app.section === "settings", "the settings did not open without a flake");
                test.app.showSection("overview");
            },
            delay: 300
        }
    ];
}
