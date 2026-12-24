.pragma library
.import "../main/kinds.js" as Kinds
.import "fleet.js" as Fleet
.import "fleetshots.js" as Shots

// scripts/selftest.sh gives the hive a remote that has two commits more.
function steps(test) {
    const git = () => test.app.generationsModel;
    const history = name => test.findChild(test.app.sectionPages.history, name);
    const banner = () => test.findChild(test.app.sectionPages.overview, "behindMessage");
    const ended = behind => !test.app.systemModel.running && git().git_behind === behind;

    return [
        {
            name: "git remote: nothing is new before a fetch",
            run: () => test.app.showSection("history"),
            timeout: 20000,
            until: () => git().git_status.state === "same" && history("gitFetch") !== null,
            then: () => {
                test.check(!history("gitPull").visible, "Pull is offered with nothing to pull");
                history("gitFetch").clicked();
            }
        },
        {
            name: "git remote: a fetch lists the new commits",
            timeout: 30000,
            until: () => ended(2) && !history("gitWorking").visible,
            then: () => {
                const subject = history("gitSubject");
                test.check(test.app.systemModel.last_result === Kinds.outcomeOk, "fetch failed: " + git().git_problem);
                test.check(test.shownAsPlainText(subject) && subject.text === "gamma: <b>add</b> notes", "newest commit " + subject.text);
                test.check(history("gitPull").visible && history("gitPull").enabled, "Pull is not offered");
                test.shot("history-git-remote");
            },
            delay: 800
        },
        {
            name: "git remote: the overview tells about it",
            run: () => test.app.showSection("overview"),
            timeout: 10000,
            until: () => banner() !== null && banner().visible,
            then: () => test.check(test.renderedText(banner()).includes("origin/"), "the message names no branch")
        },
        Shots.withMessage(test, "overview-behind", banner),
        {
            name: "git remote: a pull brings them",
            run: () => {
                test.app.showSection("history");
                history("gitPull").clicked();
            },
            timeout: 30000,
            until: () => ended(0),
            then: () => {
                test.check(git().git_problem === "" && git().git_status.state === "same", "pull failed: " + git().git_problem);
                test.check(!history("gitPull").visible, "Pull is still offered");
            }
        },
        {
            name: "git remote: the flake loads again",
            timeout: 120000,
            until: () => test.app.systemModel.target_ready && !test.app.fleetModel.loading,
            then: () => test.check(test.app.systemModel.target_error === "", "the flake failed to load: " + test.app.systemModel.target_error)
        },
        {
            name: "git remote: back to the fleet",
            run: () => test.app.showSection("fleet"),
            timeout: 60000,
            until: () => Fleet.row(test, "alpha") !== null
        }
    ];
}
