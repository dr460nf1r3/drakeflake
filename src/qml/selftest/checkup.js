.pragma library
.import "../main/kinds.js" as Kinds

function top(test) {
    return test.app.pageStack.items[test.app.pageStack.depth - 1];
}

function steps(test) {
    const model = () => test.app.checkupModel;
    const page = () => test.app.pageStack.items[0];
    const kinds = () => model().rows.map(row => row.kind).join();

    return [
        {
            name: "check-up runs when the page opens",
            run: () => test.app.showSection("checkup"),
            timeout: 60000,
            until: () => model().checked && !model().checking,
            then: () => {
                test.check(model().error === "" && model().problems.length === 0, "check-up: " + model().error + model().problems.join());
                test.check(model().missing.length === 0, "missing: " + model().missing.join());
                test.check(kinds() === "package,dead,lint", "findings: " + JSON.stringify(model().rows));
                test.check(test.findChild(page(), "findingPlace").text === "leftovers.nix, line 4", "place: " + test.findChild(page(), "findingPlace").text);
            },
            delay: 500
        },
        {
            name: "screenshot check-up",
            run: () => test.shot("09p-checkup")
        },
        {
            name: "check-up shows one kind",
            run: () => page().kind = "unused",
            then: () => {
                test.check(test.findChild(page(), "checkupPlaceholder").visible, "no word that this kind is not there");
                test.check(page().fixable.length === 0, "hidden findings would be fixed");
                page().kind = "";
            },
            delay: 300
        },
        {
            name: "check-up prepares every fix",
            run: () => page().reviewFixes(page().fixable),
            timeout: 30000,
            until: () => !model().planning,
            then: () => {
                test.check(model().plan.length === 1 && model().plan[0].file === "leftovers.nix", "plan: " + JSON.stringify(model().plan) + model().error);
                test.check(model().plan[0].diff.includes("+{ pkgs, ... }:"), "diff: " + model().plan[0].diff);
                test.check(model().plan[0].diff.includes("+  programs.git.enable = pkgs.stdenv.isLinux;"), "diff: " + model().plan[0].diff);
                test.check(model().plan[0].diff.includes("+  environment.systemPackages = [ pkgs.hello ];"), "diff: " + model().plan[0].diff);
            },
            delay: 500
        },
        {
            name: "screenshot check-up fixes",
            run: () => test.shot("09q-fixes")
        },
        {
            name: "check-up changes the file and checks again",
            run: () => top(test).actions.find(action => action.objectName === "applyChanges").trigger(),
            timeout: 60000,
            until: () => !test.app.systemModel.running && !model().checking && model().rows.length === 0,
            then: () => {
                test.check(test.app.systemModel.last_result === Kinds.outcomeOk, "the fix failed");
                test.check(test.app.pageStack.depth === 1, "the review stays open");
                test.check(test.findChild(page(), "checkupPlaceholder").text === "Nothing to tidy up", "placeholder: " + test.findChild(page(), "checkupPlaceholder").text);
            },
            delay: 500
        }
    ];
}
