.pragma library
.import "../main/kinds.js" as Kinds

const probe = "services.openssh.enable";

function top(test) {
    return test.app.pageStack.items[test.app.pageStack.depth - 1];
}

function action(test) {
    return top(test).actions.find(action => action.objectName === "compareAction");
}

function steps(test) {
    const model = () => test.app.generationsModel;

    return [
        {
            name: "compare: save another value",
            run: () => {
                test.check(test.app.changeModel.stage_option(probe, "boolean", "false") === "", "stage failed");
                test.app.startApply("save");
            },
            timeout: 120000,
            until: () => !test.app.systemModel.running && test.app.systemModel.last_result !== "" && test.app.changeModel.count === 0,
            then: () => test.check(test.app.systemModel.last_result === Kinds.outcomeOk, "save failed")
        },
        {
            name: "compare: open from the newest history entry",
            run: () => {
                test.app.showSection("history");
                model().load_history();
            },
            until: () => !model().history_loading && test.findChild(test.app.sectionPages.history, "compareEntry") !== null,
            then: () => test.findChild(test.app.sectionPages.history, "compareEntry").clicked(),
            delay: 800
        },
        {
            name: "compare: the commit of that time is chosen",
            timeout: 30000,
            until: () => model().revisions.known && model().revisions.commits.length >= 2,
            then: () => {
                const page = top(test);
                test.check(page.from === model().revisions.commits[1].hash, "compares from " + page.from);
                test.check(page.to === "now", "compares to " + page.to);
                test.check(action(test).enabled, "Compare is off");
                action(test).trigger();
            }
        },
        {
            name: "compare: the changed option",
            timeout: 600000,
            until: () => !model().comparing,
            then: () => {
                const rows = top(test).rows;
                test.log("differences: " + JSON.stringify(rows));
                test.check(model().comparison_error === "", "comparison failed: " + model().comparison_error);

                // sshd also brings a user, a group and a package.
                const changed = rows.find(row => row.name === probe);
                test.check(changed && changed.kind === "changed" && changed.lines[0] === "true → false", "wrong differences");
            },
            delay: 800
        },
        {
            name: "screenshot compare",
            run: () => test.shot("13c-compare")
        },
        {
            name: "compare: a commit is not compared with itself",
            run: () => {
                const page = top(test);
                page.to = page.from;
                test.check(!action(test).enabled, "a commit can be compared with itself");
                test.check(page.rows.length === 0, "the result of other commits stays");
                test.app.pageStack.pop();
            }
        }
    ];
}
