.pragma library
.import "../main/kinds.js" as Kinds

const device = "boot.loader.grub.device";
const moved = "programs.htop.enable";
const oldName = "services.xserver.layout";

function top(test) {
    return test.app.pageStack.items[test.app.pageStack.depth - 1];
}

function own(test) {
    return test.app.ownFilesModel.view;
}

function trigger(test, name) {
    top(test).actions.find(action => action.objectName === name).trigger();
}

function diffOf(test, file) {
    const change = own(test).plan.find(each => each.file === file);
    return change ? change.diff : "";
}

function planned(test) {
    return !own(test).planning && (own(test).plan.length > 0 || own(test).error !== "");
}

function write(test, name, shot) {
    return [
        {
            name: name + ": screenshot of the review",
            run: () => test.shot(shot),
            delay: 400
        },
        {
            name: name + ": the files are written and the value is checked",
            run: () => trigger(test, "applyChanges"),
            timeout: 600000,
            until: () => !test.app.systemModel.running && !["", "writing", "checking"].includes(own(test).outcome.state),
            then: () => {
                test.check(own(test).outcome.state === "done", "outcome: " + JSON.stringify(own(test).outcome));
                trigger(test, "closeReview");
                test.check(own(test).outcome.state === "" && own(test).plan.length === 0, "the change stays after its page is closed");
            },
            delay: 500
        }
    ];
}

function openChange(test, name) {
    return {
        name: name + ": the editor opens from the place of the setting",
        run: () => test.app.showOption(device),
        timeout: 600000,
        until: () => {
            const button = test.valueSettled(device) ? test.findChild(top(test), "changeInFile") : null;
            return button !== null && button.visible && button.enabled;
        },
        then: () => {
            test.findChild(top(test), "changeInFile").clicked();
            const action = top(test).actions.find(each => each.objectName === "showOwnChange");
            test.check(action && !action.enabled, "the value that is there can be written again");
        },
        delay: 600
    };
}

function planChange(test, name, value) {
    return {
        name: name + ": the change is shown first",
        run: () => {
            top(test).editText = value;
            trigger(test, "showOwnChange");
        },
        timeout: 120000,
        until: () => planned(test),
        then: () => {
            const diff = diffOf(test, "configuration.nix");
            test.check(own(test).plan.length === 1 && diff.includes("+  boot.loader.grub.device = \"" + value + "\";"), "plan: " + JSON.stringify(own(test).plan) + own(test).error);
            test.check(own(test).plan[0].hosts.includes(test.host), "hosts: " + own(test).plan[0].hosts);
        },
        delay: 500
    };
}

function change(test) {
    return [
        openChange(test, "own file"),
        {
            name: "screenshot own file editor",
            run: () => test.shot("09r-own-change"),
            delay: 400
        },
        planChange(test, "own file", "/dev/vda"),
        ...write(test, "own file", "09s-own-review"),
        openChange(test, "own file back"),
        planChange(test, "own file back", "nodev"),
        ...write(test, "own file back", "09t-own-review-back")
    ];
}

function rename(test) {
    const page = () => test.app.pageStack.items[0];

    const button = () => {
        let row = test.findText(page(), "upgradeOption", oldName);

        while (row && !test.findChild(row, "upgradeRename"))
            row = row.parent;

        return test.findChild(row, "upgradeRename");
    };

    return [
        {
            name: "own rename: the new name is shown first",
            run: () => {
                test.app.showSection("upgrade");
                const rename = button();
                test.check(rename && rename.visible, "an old name in a file of the user cannot be renamed");
                rename.clicked();
            },
            timeout: 120000,
            until: () => planned(test),
            then: () => test.check(diffOf(test, "configuration.nix").includes("+  services.xserver.xkb.layout = \"us\";"), "plan: " + JSON.stringify(own(test).plan) + own(test).error),
            delay: 500
        },
        ...write(test, "own rename", "09u-own-rename"),
        {
            name: "own rename: the Upgrade Assistant checks again",
            timeout: 120000,
            until: () => !test.app.upgradeModel.checking && !test.app.upgradeModel.rows.some(row => row.option === oldName),
            then: () => test.check(test.app.upgradeModel.error === "", "the check failed: " + test.app.upgradeModel.error)
        }
    ].map(step => Object.assign({
            skip: () => test.app.systemModel.home_users.length === 0
        }, step));
}

function move(test) {
    const target = () => test.findText(top(test), "moveTarget", "configuration.nix");

    return [
        {
            name: "own move: save a setting",
            run: () => {
                test.check(test.app.changeModel.stage_option(moved, "boolean", "true") === "", "stage failed");
                test.app.startApply("save");
            },
            timeout: 120000,
            until: () => !test.app.systemModel.running && test.app.systemModel.last_result !== "" && test.app.changeModel.count === 0,
            then: () => test.check(test.app.systemModel.last_result === Kinds.outcomeOk, "save failed")
        },
        {
            name: "own move: a value that a file already sets stays",
            run: () => {
                test.app.showOption("networking.hostName");
                test.findChild(top(test), "moveToMyFiles").clicked();
            },
            timeout: 600000,
            until: () => !own(test).listing,
            then: () => {
                test.check(own(test).targets.length === 0 && own(test).targetsError.includes("configuration.nix already sets this option"), "targets: " + JSON.stringify(own(test).targets) + own(test).targetsError);
                test.app.pageStack.pop();
            },
            delay: 500
        },
        {
            name: "own move: the files of the host are offered",
            run: () => {
                test.app.showOption(moved);
                test.findChild(top(test), "moveToMyFiles").clicked();
            },
            timeout: 600000,
            until: () => !own(test).listing && target() !== null,
            then: () => test.check(!own(test).targets.some(each => each.file.startsWith("drakeflake") || each.file === "flake.nix"), "targets: " + JSON.stringify(own(test).targets)),
            delay: 500
        },
        {
            name: "screenshot own move targets",
            run: () => test.shot("13d-own-targets"),
            delay: 400
        },
        {
            name: "own move: both files are shown first",
            run: () => target().clicked(),
            timeout: 120000,
            until: () => planned(test),
            then: () => {
                test.check(diffOf(test, "configuration.nix").includes("+  programs.htop.enable = true;"), "plan: " + JSON.stringify(own(test).plan) + own(test).error);
                test.check(own(test).plan.some(each => each.file.startsWith("drakeflake")), "the generated file keeps the setting");
            },
            delay: 500
        },
        ...write(test, "own move", "13e-own-move"),
        {
            name: "own move: the setting is no longer managed",
            run: () => test.app.showSection("changes"),
            timeout: 60000,
            until: () => test.app.changeModel.option_state(moved) !== "managed",
            delay: 800
        },
        {
            name: "screenshot managed settings with the move button",
            run: () => test.shot("13f-managed-move")
        }
    ];
}
