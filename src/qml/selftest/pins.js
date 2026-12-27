.pragma library

function pins(test) {
    return test.app.pinsModel;
}

function page(test) {
    return test.app.pageStack.items[0];
}

function sources(test) {
    return test.app.changeModel.source_list();
}

function tracked(test) {
    return test.app.pullsModel.pulls.find(pull => pull.number === 605218);
}

function steps(test) {
    const only = list => list.map(step => Object.assign({
                skip: () => test.offline
            }, step));

    return only([].concat(fromPull(test), onInputs(test), hardware(test)));
}

function fromPull(test) {
    const sheet = () => page(test).pinSheet;

    return [
        {
            name: "a pull request to take a package from",
            run: () => {
                test.stagedBefore = test.app.changeModel.count;
                test.app.showSection("pulls");
                test.app.pullsModel.add("605218", "");
            },
            until: () => tracked(test) !== undefined && test.findChild(page(test), "pullRow") !== null
        },
        {
            name: "the sheet suggests the package of the pull request",
            run: () => test.findChild(page(test), "pullRow").takeRequested(),
            until: () => sheet().attr === "cowsay",
            then: () => test.check(test.findChild(sheet().contentItem, "pinUnreviewed").visible, "no warning about code nobody reviewed"),
            delay: 600
        },
        {
            name: "screenshot package from a pull request",
            run: () => test.shot("09m-pin-sheet")
        },
        {
            name: "the version of the pull request is shown",
            run: () => sheet().lookUp(),
            until: () => pins(test).job === "" && (pins(test).found !== null || pins(test).error !== ""),
            then: () => {
                test.check(pins(test).error === "", "look up: " + pins(test).error);
                test.check(pins(test).found.version === "3.8.4", "version: " + JSON.stringify(pins(test).found));
            },
            delay: 600
        },
        {
            name: "screenshot found package",
            run: () => test.shot("09m-pin-found")
        },
        {
            name: "the package is staged from the pull request",
            run: () => {
                test.findChild(sheet().contentItem, "pinNote").text = "Fixes a <b>crash</b>";
                sheet().stage();
            },
            until: () => sources(test).length === 1,
            then: () => {
                const preview = test.app.changeModel.preview();
                test.check(preview.includes("archive/6052180000000000000000000000000000000000.tar.gz"), "the preview names no revision: " + preview);
                test.check(preview.includes("pr-605218"), "the preview has no source: " + preview);
                test.check(test.app.changeModel.count === test.stagedBefore + 1, "staged " + test.app.changeModel.count);
                test.app.showSection("changes");
            },
            delay: 600
        },
        {
            name: "screenshot staged package from a pull request",
            run: () => test.shot("09m-pin-staged")
        },
        {
            name: "a package that is not in the channel is refused",
            run: () => pins(test).look_up("no-such-package", "channel:nixos-unstable"),
            until: () => pins(test).job === "" && pins(test).error !== "",
            then: () => {
                test.check(pins(test).found === null, "a missing package can be staged");
                test.check(pins(test).error.includes("no-such-package"), "refusal: " + pins(test).error);
                pins(test).forget();
            }
        }
    ];
}

function onInputs(test) {
    return [
        {
            name: "the inputs page lists the pinned source",
            run: () => test.app.showSection("inputs"),
            until: () => test.findChild(page(test), "pinnedSource") !== null,
            then: () => {
                const entry = test.findChild(page(test), "sourcePackage");
                test.check(test.shownAsPlainText(entry), "the note is not plain text");
                pins(test).check();
            }
        },
        {
            name: "the check says whether it is the newest commit",
            until: () => pins(test).job === "",
            then: () => {
                test.check(pins(test).error === "", "check: " + pins(test).error);
                test.check(test.findChild(page(test), "sourceState").text === "up to date", "tag: " + test.findChild(page(test), "sourceState").text);
                pins(test).update("pull:605218");
            }
        },
        {
            name: "an update without a newer commit stages nothing",
            until: () => pins(test).job === "" && pins(test).current !== "",
            then: () => {
                test.check(test.app.changeModel.count === test.stagedBefore + 1, "an update without news staged a change");
                const list = test.findChild(page(test), "pinnedSource");
                const flick = page(test).flickable;
                flick.contentY = Math.max(flick.originY, list.mapToItem(flick.contentItem, 0, list.height).y - flick.height);
            },
            delay: 600
        },
        {
            name: "screenshot pinned sources",
            run: () => test.shot("09m-pin-inputs")
        },
        {
            name: "remove takes the package and its source away",
            run: () => test.findChild(page(test), "removeSource").clicked(),
            until: () => sources(test).length === 0,
            then: () => {
                test.check(test.app.changeModel.count === test.stagedBefore, "changes are left: " + test.app.changeModel.count);
                pins(test).dismiss();
                test.app.pullsModel.remove("NixOS/nixpkgs", 605218);
            }
        }
    ];
}

function hardware(test) {
    const flickTo = name => {
        const item = test.findChild(page(test), name);
        const flick = page(test).flickable;
        flick.contentY = Math.max(0, Math.min(item.mapToItem(flick.contentItem, 0, 0).y - 100, flick.contentHeight - flick.height));
    };

    return [
        {
            name: "the actions page knows the hardware",
            run: () => test.app.showSection("actions"),
            until: () => pins(test).hardware !== null,
            then: () => {
                test.check(pins(test).hardware.name === "LENOVO ThinkPad T480", "hardware: " + JSON.stringify(pins(test).hardware));
                test.check(pins(test).modules === null, "the module list was read without being asked");
                pins(test).find_modules();
            }
        },
        {
            name: "only the module of the model is offered",
            until: () => pins(test).job === "",
            then: () => {
                test.check(pins(test).error === "", "modules: " + pins(test).error);
                test.check(pins(test).modules.join() === "lenovo-thinkpad-t480", "modules: " + pins(test).modules.join());
                flickTo("findModules");
            },
            delay: 800
        },
        {
            name: "screenshot hardware tips",
            run: () => test.shot("09m-hardware")
        },
        {
            name: "a module is staged as an import",
            run: () => test.findChild(page(test), "stageModule").clicked(),
            until: () => sources(test).length === 1,
            then: () => {
                test.check(test.app.changeModel.preview().includes("lenovo/thinkpad/t480"), "the preview imports no module: " + test.app.changeModel.preview());
                test.app.showSection("changes");
            },
            delay: 600
        },
        {
            name: "screenshot staged module",
            run: () => test.shot("09m-hardware-staged")
        },
        {
            name: "the module is unstaged",
            run: () => test.app.changeModel.unstage("module:lenovo/thinkpad/t480"),
            until: () => sources(test).length === 0 && test.app.changeModel.count === test.stagedBefore
        }
    ];
}
