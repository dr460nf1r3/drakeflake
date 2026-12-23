.pragma library
.import "../main/kinds.js" as Kinds

const probe = "services.openssh.enable";

function second(test) {
    return test.flake.replace(/flake$/, "second");
}

function fields(test, name) {
    return {
        name: name,
        flake: second(test),
        host: test.host,
        managed: ""
    };
}

function loaded(test, name) {
    const flake = name === "Servers" ? second(test) : test.flake;
    const system = test.app.systemModel;
    return test.app.targetsModel.active === name && system.target_ready && system.managed_path === flake + "/drakeflake.nix" && test.app.changeModel.ready;
}

function row(test, name) {
    const label = test.findText(test.app.sectionPages.settings, "targetRowName", name);
    let item = label;
    while (item && item.objectName !== "targetRow")
        item = item.parent;
    return item;
}

function steps(test) {
    const targets = () => test.app.targetsModel;
    const guard = () => test.app.targetGuard;
    let first = "";

    return [
        {
            name: "targets: load the flake under its first name",
            run: () => {
                test.app.changeModel.clear();
                test.app.systemModel.retarget(test.flake, test.host, "");
                first = targets().active;
                test.check(targets().targets.length === 1, "a fresh config has " + targets().targets.length + " targets");
            },
            timeout: 600000,
            until: () => loaded(test, first)
        },
        {
            name: "targets: add a second one",
            run: () => {
                test.app.showSection("settings");
                test.check(targets().add(fields(test, first)) !== "", "a second target took the name of the first");
                test.check(targets().add(fields(test, "Servers")) === "", "the second target was refused");
            },
            timeout: 10000,
            until: () => row(test, "Servers") !== null,
            then: () => {
                const page = test.app.sectionPages.settings;
                page.flickable.contentY = row(test, "Servers").mapToItem(page.flickable.contentItem, 0, 0).y - 200;
            },
            delay: 600
        },
        {
            name: "screenshot targets",
            run: () => test.shot("10c-targets"),
            delay: 600
        },
        {
            name: "targets: the sheet to edit one",
            run: () => test.findChild(row(test, "Servers"), "targetEdit").clicked(),
            delay: 800
        },
        {
            name: "screenshot target sheet",
            run: () => test.shot("10d-target-sheet"),
            delay: 600
        },
        {
            name: "targets: a change asks before the switch",
            run: () => {
                const sheet = test.app.sectionPages.settings.targetSheet;
                test.check(sheet.opened && sheet.editing === "Servers", "the sheet edits " + sheet.editing);
                sheet.close();
                test.app.showSection("options");
                test.check(test.app.changeModel.stage_option(probe, "boolean", "true") === "", "stage failed");
                guard().request("Servers");
                test.check(targets().active === first, "switched without asking");
            },
            timeout: 10000,
            until: () => guard().dialog.opened,
            delay: 600
        },
        {
            name: "screenshot switch question",
            run: () => test.shot("10e-target-question"),
            delay: 600
        },
        {
            name: "targets: a draft waits and the page stays",
            run: () => guard().switchNow(),
            timeout: 600000,
            until: () => loaded(test, "Servers"),
            then: () => {
                test.check(test.app.section === "options", "the switch opened " + test.app.section);
                test.check(test.app.changeModel.count === 0, "the draft moved to the other target");
                test.shot("10f-target-switched");
            },
            delay: 600
        },
        {
            name: "targets: the menu opens from the menu bar",
            run: () => test.app.menuBar.targetAction.trigger(),
            delay: 800
        },
        {
            name: "screenshot target menu",
            run: () => {
                test.shot("10g-target-menu");
                test.check(test.findChild(test.app.globalDrawer.header, "targetButton").menu.opened, "the menu did not open");
            },
            delay: 600
        },
        {
            name: "targets: a running operation refuses the switch",
            run: () => {
                test.findChild(test.app.globalDrawer.header, "targetButton").menu.close();
                test.check(test.app.changeModel.stage_option(probe, "boolean", "true") === "", "stage failed");
                test.app.startApply("save");
                test.check(targets().switch_to(first) !== "", "switched during a save");
                test.check(targets().active === "Servers", "the refused switch was stored");
            },
            timeout: 120000,
            until: () => !test.app.systemModel.running && test.app.systemModel.last_result !== ""
        },
        {
            name: "targets: rename the loaded one and switch back",
            run: () => {
                test.check(test.app.systemModel.last_result === Kinds.outcomeOk, "save failed:\n" + test.app.consoleModel.log_text());
                test.check(targets().edit("Servers", fields(test, "Infra")) === "", "the rename was refused");
                test.check(targets().active === "Infra", "the renamed target is no longer the loaded one");
                test.check(targets().remove("Infra") !== "", "the loaded target was removed");
                guard().request(first);
            },
            timeout: 600000,
            until: () => loaded(test, first) && test.app.changeModel.count === 1,
            then: () => {
                test.app.changeModel.clear();
                test.check(targets().remove("Infra") === "", "the other target was not removed");
                test.check(targets().targets.length === 1, "the removed target is still listed");
            }
        }
    ];
}

function darwin(test) {
    const button = () => test.findChild(test.app.globalDrawer.header, "targetButton");

    return [
        {
            name: "darwin: the targets open from the menu",
            run: () => test.app.menuBar.targetAction.trigger(),
            timeout: 5000,
            until: () => button().menu.opened,
            then: () => button().menu.close()
        }
    ];
}
