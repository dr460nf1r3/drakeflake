.pragma library
.import "../main/kinds.js" as Kinds

// scripts/selftest.sh makes a machine that started generation 41 while 42 is the default, and one recorded save.
const subject = "DrakeFlake: <b>rescue.nix</b>";

function top(test) {
    return test.app.pageStack.items[test.app.pageStack.depth - 1];
}

function banner(test, section) {
    return test.findChild(test.app.sectionPages[section], "rescueMessage");
}

function action(item, name) {
    return item.actions.find(action => action.objectName === name);
}

// The flake that is loaded first is in no git repository, so nothing is recorded for it.
function notNow(test) {
    return [
        {
            name: "rescue: the overview tells about the older generation",
            run: () => test.app.showSection("overview"),
            timeout: 20000,
            until: () => banner(test, "overview")?.visible === true,
            then: () => {
                const text = test.renderedText(banner(test, "overview"));
                test.check(text.includes("started generation 41, the default is 42"), "the banner says " + text);
                test.shot("rescue-overview");
            },
            delay: 600
        },
        {
            name: "rescue: Not Now hides it there and keeps it on the Generations page",
            run: () => {
                action(banner(test, "overview"), "rescueNotNow").trigger();
                test.app.showSection("generations");
            },
            timeout: 20000,
            until: () => !test.app.generationsModel.generations_loading && banner(test, "generations")?.visible === true,
            then: () => {
                test.check(test.app.rescueModel.state.asked, "the answer was not remembered");
                action(banner(test, "generations"), "rescueShow").trigger();
            }
        },
        {
            name: "rescue: a generation without a record gets no undo",
            timeout: 60000,
            until: () => top(test).isRescue === true && !test.app.rescueModel.comparing,
            then: () => {
                test.check(test.findChild(top(test), "rescueNoRecord").visible, "the page does not say that there is no record");
                test.check(!action(top(test), "rescueUndoLast").visible, "an undo is offered");
                test.check(action(top(test), "rescueKeep").enabled, "Keep Using is off");
                test.shot("rescue-no-record");
            },
            delay: 600
        },
        {
            name: "rescue: the overview does not ask again",
            run: () => {
                test.app.pageStack.pop();
                test.app.showSection("overview");
                test.app.rescueModel.load();
            },
            delay: 1500
        },
        {
            name: "rescue: back to the options",
            run: () => {
                test.check(test.app.rescueModel.active && !banner(test, "overview").visible, "the overview asks again");
                test.app.showSection("options");
            }
        }
    ];
}

// Runs while the second flake is loaded, which is a git repository.
function undo(test, isLoaded) {
    const model = () => test.app.rescueModel;
    const revisions = () => test.app.generationsModel.revisions;

    // No git answers offline.
    return test.offline ? [] : [
        {
            name: "unapplied: the changes say what starts with the next boot",
            run: () => test.app.showSection("changes"),
            timeout: 10000,
            until: () => test.app.systemModel.unapplied === Kinds.appliedNextBoot,
            then: () => {
                const page = test.app.sectionPages.changes;
                test.check(test.findChild(page, "nothingStaged").text === "Starts with the next boot", "the page says " + test.findChild(page, "nothingStaged").text);
                test.check(test.findChild(page, "unappliedMessage").visible, "no message about the saved changes");
                test.shot("unapplied-next-boot");
            },
            delay: 600
        },
        {
            name: "unapplied: the overview says it as well after Not Now",
            run: () => test.app.showSection("overview"),
            timeout: 20000,
            until: () => test.findChild(test.app.sectionPages.overview, "unappliedMessage").visible,
            then: () => test.check(!banner(test, "overview").visible, "two messages explain the older start"),
            delay: 1000
        },
        {
            name: "screenshot unapplied overview",
            run: () => test.shot("unapplied-overview")
        },
        {
            name: "rescue: the page names the recorded save",
            run: () => test.app.showSection("generations"),
            timeout: 30000,
            until: () => model().state?.saves.length === 1 && banner(test, "generations")?.visible === true,
            then: () => action(banner(test, "generations"), "rescueShow").trigger()
        },
        {
            name: "rescue: what differs",
            timeout: 60000,
            until: () => top(test).isRescue === true && !model().comparing && model().impact !== null,
            then: () => {
                const save = test.findChild(top(test), "rescueSubject");
                test.check(test.shownAsPlainText(save) && save.text === subject, "the save is called " + save.text);
                test.check(test.findChild(top(test), "impactPackage") !== null, "no package differs");
                test.check(!action(top(test), "rescueUndoAll").visible, "there is nothing more to undo");
                test.shot("rescue-page");
            },
            delay: 600
        },
        {
            name: "rescue: the diff comes first",
            run: () => action(top(test), "rescueUndoLast").trigger(),
            timeout: 30000,
            until: () => !model().reviewing && model().review.length === 1 && action(top(test), "applyChanges").visible,
            then: () => {
                test.check(model().review[0].file === "rescue.nix", "the undo changes " + model().review[0].file);
                test.shot("rescue-review");
            },
            delay: 600
        },
        {
            name: "rescue: git adds a commit",
            run: () => action(top(test), "applyChanges").trigger(),
            timeout: 60000,
            until: () => !test.app.systemModel.running && (model().undone || model().problem !== ""),
            then: () => {
                test.check(model().problem === "", "the undo failed: " + model().problem);
                test.check(test.app.systemModel.last_result === Kinds.outcomeOk, "the operation failed");
            },
            delay: 1000
        },
        {
            name: "rescue: the flake loads again",
            timeout: 600000,
            until: isLoaded,
            then: () => test.app.generationsModel.load_revisions()
        },
        {
            name: "rescue: the old commit stays",
            timeout: 30000,
            until: () => revisions().commits.length > 0 && revisions().commits[0].subject.startsWith("Revert"),
            then: () => {
                test.check(revisions().commits[1].subject === subject, "the commit before is " + revisions().commits[1].subject);
                test.check(test.findChild(top(test), "rescueUndone").visible, "the page does not say what comes next");
                test.check(action(test.findChild(top(test), "rescueUndone"), "rescueTestBuild").visible, "no build is offered");
                test.shot("rescue-undone");
            },
            delay: 600
        },
        {
            name: "rescue: the undone save is not offered again",
            timeout: 30000,
            until: () => model().state.saves.length === 0,
            then: () => {
                test.check(!action(top(test), "rescueUndoLast").visible, "the save can be undone twice");
                test.app.pageStack.pop();
                test.app.showSection("options");
            }
        }
    ];
}
