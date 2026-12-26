.pragma library
.import "../main/kinds.js" as Kinds

function model(test) {
    return test.app.devShellsModel;
}

function page(test) {
    return test.app.pageStack.items[0];
}

function top(test) {
    return test.app.pageStack.items[test.app.pageStack.depth - 1];
}

function trigger(page, name) {
    page.actions.find(action => action.objectName === name).trigger();
}

function steps(test) {
    const only = list => list.map(step => Object.assign({
                skip: () => test.offline || !test.isPlain
            }, step));

    return only([].concat(loaded(test), broken(test), created(test), changed(test)));
}

function loaded(test) {
    return [
        {
            name: "dev shells of the loaded flake",
            run: () => test.app.showSection("devshells"),
            timeout: 120000,
            until: () => model(test).view.read && !model(test).view.reading,
            then: () => {
                const view = model(test).view;
                test.check(view.folders.length === 1 && view.folders[0].loaded, "folders: " + JSON.stringify(view.folders));
                test.check(view.shells.length === 1 && view.shells[0].name === "default", "shells: " + JSON.stringify(view.shells));
                test.check(view.shells[0].listed.join() === "hello", "listed: " + JSON.stringify(view.shells[0]));
                test.check(view.otherPlatforms === 2, "other platforms: " + view.otherPlatforms);
            },
            delay: 500
        },
        {
            name: "screenshot dev shells",
            run: () => test.shot("09x-devshells")
        }
    ];
}

function broken(test) {
    const lines = () => test.findChild(page(test).newSheet.contentItem, "shellLines");

    return [
        {
            name: "a project without git is only read after a question",
            run: () => page(test).picker.picked(test.dir + "/../broken"),
            until: () => model(test).view.folder.endsWith("/broken"),
            then: () => {
                test.check(page(test).message === "", "the folder is refused: " + page(test).message);
                test.check(!model(test).view.reading, "the project is read without a question");
                test.check(test.findChild(page(test), "shellNoGit").visible, "no warning about the copy in the store");
            },
            delay: 500
        },
        {
            name: "screenshot project without git",
            run: () => test.shot("09x-devshells-no-git")
        },
        {
            name: "a broken project shows its error as text",
            run: () => model(test).read(),
            timeout: 120000,
            until: () => !model(test).view.reading && model(test).view.error !== "",
            then: () => test.check(test.renderedText(test.findChild(page(test), "shellError")).includes("<b>project</b>"), "error: " + model(test).view.error),
            delay: 500
        },
        {
            name: "screenshot broken project",
            run: () => test.shot("09x-devshells-broken")
        },
        {
            name: "a folder with a flake.nix gets lines to paste",
            run: () => trigger(page(test), "newShell"),
            until: () => page(test).newSheet.opened,
            then: () => {
                test.check(lines().visible && lines().lines.includes("pkgs.mkShell"), "lines: " + lines().lines);
                test.check(page(test).newSheet.customFooterActions[0].text === "Open flake.nix", "a flake.nix that exists would be written");
            },
            delay: 500
        },
        {
            name: "screenshot lines for a flake.nix",
            run: () => test.shot("09x-devshells-lines")
        },
        {
            name: "the sheet closes",
            run: () => page(test).newSheet.close(),
            until: () => !page(test).newSheet.visible
        }
    ];
}

function created(test) {
    const sheet = () => page(test).newSheet;
    const inSheet = name => test.findChild(sheet().contentItem, name);

    return [
        {
            name: "an empty folder for a new project",
            run: () => page(test).picker.picked(test.dir + "/../project"),
            until: () => model(test).view.contents === "empty",
            delay: 500
        },
        {
            name: "screenshot empty folder",
            run: () => test.shot("09x-devshells-empty")
        },
        {
            name: "the empty page starts a new project",
            run: () => test.findChild(page(test), "shellsPlaceholder").helpfulAction.trigger()
        },
        {
            name: "a package is added to the empty template",
            until: () => sheet().opened,
            then: () => {
                test.check(inSheet("createRepository").checked, "no repository for an empty folder");
                test.check(inSheet("allowDirenv").visible && !inSheet("allowDirenv").checked, "direnv is allowed without a choice");
                inSheet("shellSearch").query = "hello";
                test.check(inSheet("shellSearch").shown.some(entry => entry.attr === "hello"), "hello is not found");
                inSheet("shellSearch").picked("hello");
                inSheet("allowDirenv").checked = true;
            },
            delay: 500
        },
        {
            name: "screenshot new dev shell",
            run: () => test.shot("09x-devshells-new")
        },
        {
            name: "the new files are reviewed",
            run: () => sheet().review(),
            timeout: 60000,
            until: () => !model(test).view.planning && (model(test).view.plan.length > 0 || model(test).view.planError !== ""),
            then: () => {
                const plan = model(test).view.plan;
                test.check(plan.map(change => change.file).join() === "flake.nix,.envrc", "plan: " + JSON.stringify(plan) + model(test).view.planError);
                test.check(plan[0].diff.includes("+                packages = [ pkgs.hello ];"), "diff: " + plan[0].diff);
                test.check(plan[1].diff.includes("+use flake"), "diff: " + plan[1].diff);
                test.check(test.findChild(top(test), "reviewNotes").visible, "no word about git and direnv");
            },
            delay: 500
        },
        {
            name: "screenshot review of a new dev shell",
            run: () => test.shot("09x-devshells-review")
        },
        {
            name: "the project is written and its shell is listed",
            run: () => trigger(top(test), "applyChanges"),
            timeout: 180000,
            until: () => !test.app.systemModel.running && !model(test).view.reading && model(test).view.outcome.state === "ready" && model(test).view.shells.length === 1,
            then: () => {
                const view = model(test).view;
                test.check(view.repository, "no git repository was created");
                test.check(view.shells[0].packages.some(entry => entry.name === "hello"), "shells: " + JSON.stringify(view.shells));
                test.check(view.outcome.direnv === "", "direnv: " + view.outcome.direnv);
                test.check(test.app.consoleModel.log_text().includes("$ direnv allow .envrc"), "direnv was not told");
                test.check(test.app.pageStack.depth === 1, "the review stays open");
            },
            delay: 500
        },
        {
            name: "screenshot shell of the new project",
            run: () => test.shot("09x-devshells-created")
        }
    ];
}

function changed(test) {
    return [
        {
            name: "a terminal opens with the shell",
            run: () => test.findChild(page(test), "openShell").clicked(),
            then: () => test.check(page(test).message === "", "no terminal: " + page(test).message)
        },
        {
            name: "a package is taken out of the shell",
            run: () => test.findChild(page(test), "removePackage").clicked(),
            timeout: 60000,
            until: () => model(test).view.plan.length === 1,
            then: () => {
                const plan = model(test).view.plan;
                test.check(plan[0].file === "flake.nix" && plan[0].diff.includes("+                packages = [ ];"), "diff: " + plan[0].diff);
                trigger(top(test), "applyChanges");
            }
        },
        {
            name: "the shell has no packages any more",
            timeout: 120000,
            until: () => !test.app.systemModel.running && !model(test).view.reading && model(test).view.outcome.state === "ready" && model(test).view.shells.length === 1 && model(test).view.shells[0].listed.length === 0,
            then: () => test.check(test.app.systemModel.last_result === Kinds.outcomeOk, "the change failed")
        },
        {
            name: "the projects leave the list",
            run: () => {
                for (const folder of model(test).view.folders.filter(folder => !folder.loaded))
                    model(test).forget(folder.path);
            },
            until: () => !model(test).view.reading && model(test).view.folders.length === 1,
            then: () => test.check(model(test).view.folder === model(test).view.folders[0].path, "the loaded flake is not shown again")
        }
    ];
}

function darwin(test) {
    return [
        {
            name: "a flake without dev shells says so",
            run: () => test.app.showSection("devshells"),
            timeout: 120000,
            until: () => !model(test).view.reading && (model(test).view.read || model(test).view.error !== ""),
            then: () => {
                test.check(model(test).view.error === "", "dev shells: " + model(test).view.error);
                test.check(test.findChild(page(test), "shellsPlaceholder").text === "No dev shells here", "placeholder: " + test.findChild(page(test), "shellsPlaceholder").text);
            },
            delay: 500
        }
    ];
}
