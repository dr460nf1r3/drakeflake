.pragma library
.import "ownfiles.js" as OwnFiles

const added = "programs.mtr.enable";
const single = "boot.loader.grub.device";
const moved = "programs.htop.enable";
const file = "configuration.nix";

const top = test => OwnFiles.top(test);
const own = test => OwnFiles.own(test);
const target = test => test.findText(top(test), "moveTarget", file);

function typed(test, name, option, value) {
    return {
        name: name + ": the files of the host are offered",
        run: () => test.app.showOption(option),
        timeout: 600000,
        until: () => {
            if (!test.valueSettled(option) || top(test).optionName !== option)
                return false;

            top(test).edit(value);
            const button = test.findChild(top(test), "writeToMyFile");
            return button !== null && button.visible && button.enabled;
        },
        then: () => test.findChild(top(test), "writeToMyFile").clicked(),
        delay: 600
    };
}

function write(test) {
    return [
        typed(test, "own place", added, "true"),
        {
            name: "own place: a file without the option can take it",
            timeout: 600000,
            until: () => !own(test).listing && target(test) !== null,
            then: () => {
                test.check(target(test).enabled, "targets: " + JSON.stringify(own(test).targets));
                test.shot("09u1-own-place");
            },
            delay: 500
        },
        {
            name: "own place: the change is shown first",
            run: () => target(test).clicked(),
            timeout: 120000,
            until: () => OwnFiles.planned(test),
            then: () => {
                test.check(own(test).plan.length === 1 && OwnFiles.diffOf(test, file).includes("+  " + added + " = true;"), "plan: " + JSON.stringify(own(test).plan) + own(test).error);
                test.shot("09u2-own-place-review");
            },
            delay: 500
        },
        {
            name: "own place: the value is written and nothing is staged",
            run: () => OwnFiles.trigger(test, "applyChanges"),
            timeout: 600000,
            until: () => !test.app.systemModel.running && !["", "writing", "checking"].includes(own(test).outcome.state),
            then: () => {
                test.check(own(test).outcome.state === "done", "outcome: " + JSON.stringify(own(test).outcome));
                test.check(test.app.changeModel.option_state(added) === "", "the value is staged as well");
                test.check(test.app.unstagedDrafts["option:" + added] === undefined, "the written value stays as a draft");
            },
            delay: 500
        },
        {
            name: "own place: the file is put back",
            run: () => test.app.ownFilesModel.undo(),
            timeout: 600000,
            until: () => !test.app.systemModel.running && own(test).outcome.state === "undone",
            then: () => {
                OwnFiles.trigger(test, "closeReview");
                test.check(!top(test).dirty, "the option page keeps the written value as a draft");
            },
            delay: 500
        },
        typed(test, "own place of a single value", single, "/dev/vdb"),
        {
            name: "own place of a single value: only the file that sets it can take it",
            timeout: 600000,
            until: () => !own(test).listing && target(test) !== null,
            then: () => {
                const [first, ...others] = own(test).targets;
                test.check(first.file === file && first.refusal === "" && others.every(each => each.refusal.includes(file + " already sets this option")), "targets: " + JSON.stringify(own(test).targets));
                test.shot("09u3-own-place-single");
            },
            delay: 500
        },
        {
            name: "own place of a single value: nothing is written",
            run: () => {
                test.app.pageStack.pop();
                top(test).revert();
                test.check(!top(test).dirty, "the reverted value stays");
            },
            delay: 500
        }
    ];
}

function adopt(test) {
    return [
        {
            name: "own adoption: the option page offers it",
            run: () => test.app.showOption(moved),
            timeout: 600000,
            until: () => {
                const button = test.valueSettled(moved) ? test.findChild(top(test), "adoptSetting") : null;
                return button !== null && button.visible && button.enabled;
            },
            then: () => test.shot("13g-own-adopt"),
            delay: 500
        },
        {
            name: "own adoption: both files are shown first",
            run: () => test.findChild(top(test), "adoptSetting").clicked(),
            timeout: 120000,
            until: () => OwnFiles.planned(test),
            then: () => {
                test.check(OwnFiles.diffOf(test, file).includes("-  " + moved + " = true;"), "plan: " + JSON.stringify(own(test).plan) + own(test).error);
                test.check(own(test).plan.some(each => each.file.startsWith("drakeflake") && each.diff.includes("htop")), "the generated file does not get the setting");
            },
            delay: 500
        },
        ...OwnFiles.write(test, "own adoption", "13h-own-adopt-review"),
        {
            name: "own adoption: the setting is managed and can move back",
            timeout: 600000,
            until: () => {
                const button = test.valueSettled(moved) ? test.findChild(top(test), "moveToMyFiles") : null;
                return test.app.changeModel.option_state(moved) === "managed" && button !== null && button.visible;
            },
            then: () => {
                test.check(!test.findChild(top(test), "adoptSetting").visible, "a managed setting can be adopted");
                test.findChild(top(test), "moveToMyFiles").clicked();
            },
            delay: 500
        },
        {
            name: "own adoption: the setting goes back",
            timeout: 600000,
            until: () => !own(test).listing && target(test) !== null,
            then: () => target(test).clicked(),
            delay: 500
        },
        {
            name: "own adoption: the way back is shown first",
            timeout: 120000,
            until: () => OwnFiles.planned(test),
            then: () => test.check(OwnFiles.diffOf(test, file).includes("+  " + moved + " = true;"), "plan: " + JSON.stringify(own(test).plan) + own(test).error),
            delay: 500
        },
        ...OwnFiles.write(test, "own adoption back", "13i-own-adopt-back"),
        {
            name: "own adoption: the setting is no longer managed",
            run: () => test.app.showSection("changes"),
            timeout: 60000,
            until: () => test.app.changeModel.option_state(moved) !== "managed",
            delay: 500
        }
    ];
}
