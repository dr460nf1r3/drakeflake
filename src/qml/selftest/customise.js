.pragma library
.import "../main/kinds.js" as Kinds

function steps(test) {
    const model = () => test.app.customiseModel;
    const page = () => test.app.pageStack.currentItem;
    const find = name => test.findChild(page(), name);
    const action = name => page().actions.find(action => action.objectName === name);
    const names = () => find("packageDetails").count;
    const customise = () => find("packageTabs").picked("customise");
    const ready = () => model().job === "" && (model().info !== null || model().error !== "");

    return [
        {
            name: "a package offers to be customised",
            run: () => {
                test.stagedBefore = test.app.changeModel.count;
                test.app.showPackage("waybar");
            },
            timeout: 120000,
            until: () => test.app.packageModel.details("waybar").state === "ready",
            then: () => customise()
        },
        {
            name: "its arguments are read",
            timeout: 120000,
            until: () => model().attr === "waybar" && ready(),
            then: () => {
                test.check(model().error === "", "arguments: " + model().error);
                test.check(names() > 20, "arguments: " + names());
                test.check(model().argument("mprisSupport").kind === "switch", "mprisSupport: " + JSON.stringify(model().argument("mprisSupport")));
            },
            delay: 800
        },
        {
            name: "screenshot arguments",
            run: () => test.shot("09r-customise")
        },
        {
            name: "a package argument shows what could fit",
            run: () => page().argumentSheet.show("gtkmm3"),
            until: () => page().argumentSheet.opened,
            then: () => {
                const info = model().argument("gtkmm3");
                test.check(info.suggestions.some(entry => entry.current), "no suggestion is marked as the current one: " + JSON.stringify(info.suggestions));
                test.check(info.suggestions.some(entry => !entry.current), "no other package is suggested");
            },
            delay: 600
        },
        {
            name: "screenshot argument",
            run: () => test.shot("09r-customise-argument")
        },
        {
            name: "changes that are not staged survive the page",
            run: () => {
                page().argumentSheet.close();
                model().set_argument("mprisSupport", "switch", false);
                test.app.pageStack.removePage(page());
                test.app.showSection("changes");
            },
            until: () => find("draftsMessage")?.visible === true,
            then: () => test.check(find("draftsMessage").text.includes("waybar"), "the drafts are: " + find("draftsMessage").text),
            delay: 500
        },
        {
            name: "screenshot customisation that is not staged",
            run: () => test.shot("09r-customise-draft")
        },
        {
            name: "the kept changes open again",
            run: () => find("draftsMessage").actions[0].trigger(),
            timeout: 120000,
            until: () => page().tab === "customise" && model().attr === "waybar" && ready(),
            then: () => {
                test.check(model().argument("mprisSupport").draft?.switch === false, "the change is lost: " + JSON.stringify(model().argument("mprisSupport")));
                model().reset_argument("mprisSupport");
                test.check(test.app.drafts.customised("waybar") === "", "a change that was taken back is still a draft");
            }
        },
        {
            name: "a wrong value is found by the check",
            run: () => {
                page().argumentSheet.close();
                const problem = model().set_argument("gtkmm3", "expression", "pkgs.noSuchPackage");
                test.check(problem === "", "an expression is refused: " + problem);
                action("customiseStage").trigger();
            },
            timeout: 120000,
            until: () => model().job === "",
            then: () => {
                test.check(model().culprit === "gtkmm3", "blamed: " + model().culprit + " for " + model().error);
                test.check(test.app.changeModel.count === test.stagedBefore, "a wrong value was staged");
            },
            delay: 600
        },
        {
            name: "screenshot wrong value",
            run: () => test.shot("09r-customise-error")
        },
        {
            name: "a patch is shown before it is used",
            run: () => {
                model().reset_argument("gtkmm3");
                model().set_argument("mprisSupport", "switch", false);
                page().customising.picked = "build";
            },
            until: () => find("patchUrl") !== null,
            then: () => {
                find("patchUrl").text = "https://example.org/selftest.patch";
                find("patchDownload").clicked();
            },
            skip: () => test.offline
        },
        {
            name: "the text of the patch",
            until: () => model().job === "" && (model().error !== "" || find("buildChanges").patchSheet.opened),
            then: () => {
                test.check(model().error === "", "patch: " + model().error);
                test.check(find("buildChanges").patchSheet.opened, "the patch is not shown");
                test.check(model().draft.patches.length === 0, "the patch was used without a question");
            },
            delay: 600,
            skip: () => test.offline
        },
        {
            name: "screenshot patch",
            run: () => test.shot("09r-customise-patch"),
            skip: () => test.offline
        },
        {
            name: "the patch is used",
            run: () => model().take_patch(),
            until: () => !find("buildChanges").patchSheet.visible,
            then: () => test.check(model().draft.patches.length === 1, "patches: " + JSON.stringify(model().draft.patches)),
            delay: 300,
            skip: () => test.offline
        },
        {
            name: "screenshot patches and flags",
            run: () => {
                model().set_argument("mprisSupport", "switch", false);
                page().customising.picked = "build";
            },
            then: () => test.shot("09r-customise-build"),
            delay: 500
        },
        {
            name: "a test build needs no change of the flake",
            run: () => {
                model().set_extra("mesonFlags", "-Dselftest=true");
                action("customiseTest").trigger();
                test.check(model().error === "", "test build: " + model().error);
            },
            timeout: 60000,
            until: () => !test.app.systemModel.running && test.app.consoleModel.log_text().includes("recorded build of waybar"),
            then: () => {
                test.check(test.app.systemModel.last_result === Kinds.outcomeOk, "the test build failed");
                test.check(test.app.changeModel.count === test.stagedBefore, "the test build staged a change");
            }
        },
        {
            name: "the customised package is staged",
            run: () => action("customiseStage").trigger(),
            timeout: 120000,
            until: () => model().job === "" && (test.app.changeModel.count === test.stagedBefore + 1 || model().error !== ""),
            then: () => {
                test.check(model().error === "", "check: " + model().error);
                const preview = test.app.changeModel.preview();
                test.check(preview.includes("mprisSupport = false"), "the preview has no argument: " + preview);
                test.check(preview.includes("-Dselftest=true"), "the preview has no flag: " + preview);
                test.check(test.app.changeModel.customised("waybar") === "package", "scope: " + test.app.changeModel.customised("waybar"));
                test.app.showSection("changes");
            },
            delay: 600
        },
        {
            name: "screenshot staged customisation",
            run: () => {
                test.check(test.findText(test.app.sectionPages.changes, "stagedChangeValue", "mprisSupport = false") !== null, "the row does not show the new value");
                test.shot("09r-customise-staged");
            }
        },
        {
            name: "the package page tells that it is customised",
            run: () => test.app.showPackage("waybar"),
            until: () => find("packageCustomised") !== null,
            then: () => test.check(find("packageCustomised").visible, "the package has no tag"),
            delay: 500
        },
        {
            name: "screenshot customised package",
            run: () => test.shot("09r-customise-tag")
        },
        {
            name: "a user gets the customised package too",
            run: () => {
                const changes = test.app.changeModel;
                test.check(changes.stage_package_in("waybar", true, "user:test") === "", "waybar is not staged for the user");
                const preview = changes.preview();
                test.check(/test\.packages = \[[^\]]*customised\.waybar/.test(preview), "the user has the plain package: " + preview);
                changes.stage_package_in("waybar", false, "user:test");
                test.check(changes.count === test.stagedBefore + 1, "waybar is still staged for the user");
            }
        },
        {
            name: "a library is opened",
            run: () => {
                test.app.showPackage("zlib");
                customise();
            },
            timeout: 120000,
            until: () => model().attr === "zlib" && ready(),
            then: () => test.check(model().error === "", "zlib: " + model().error)
        },
        {
            name: "an overlay the system cannot use is refused",
            run: () => {
                model().set_everywhere(true);
                model().set_extra("nativeBuildInputs", "cmake");
                action("customiseStage").trigger();
            },
            timeout: 300000,
            until: () => model().job === "",
            then: () => {
                test.check(model().error.includes("needs the package itself"), "the overlay was accepted: " + model().error);
                test.check(!model().checked && test.app.changeModel.customised("zlib") === "", "the overlay was staged");
            },
            delay: 600
        },
        {
            name: "screenshot refused overlay",
            run: () => test.shot("09r-customise-refused")
        },
        {
            name: "a package of a set has no overlay",
            run: () => {
                test.app.changeModel.unstage("custom:waybar");
                test.app.showPackage("python3Packages.numpy");
                customise();
            },
            timeout: 120000,
            until: () => model().attr === "python3Packages.numpy" && ready(),
            then: () => {
                test.check(model().error === "", "numpy: " + model().error);
                test.check(test.app.pageStack.depth === 2, "columns with the second package: " + test.app.pageStack.depth);
                test.check(!find("customiseScope").enabled, "an overlay is offered for a package of a set");
                test.check(test.app.changeModel.count === test.stagedBefore, "changes are left: " + test.app.changeModel.count);
                test.app.showSection("packages");
            }
        }
    ];
}
