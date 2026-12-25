.pragma library

const option = "services.openssh.enable";

function steps(test) {
    const model = () => test.app.checkupModel;
    const top = () => test.app.pageStack.items[test.app.pageStack.depth - 1];
    const found = () => model().rows.filter(row => row.kind === "useless" && row.text === option);

    const set = value => ({
                name: "without effect: " + option + " becomes " + value,
                run: () => {
                    model().plan_change(option, "boolean", "configuration.nix", value);
                },
                timeout: 120000,
                until: () => !model().own_files.planning && (model().own_files.plan.length > 0 || model().own_files.error !== ""),
                then: () => {
                    test.check(model().own_files.error === "", "plan: " + model().own_files.error);
                    model().apply_own();
                }
            });

    const written = {
        name: "without effect: the file is written",
        timeout: 600000,
        until: () => !test.app.systemModel.running && !["", "writing", "checking"].includes(model().own_files.outcome.state),
        then: () => {
            test.check(model().own_files.outcome.state === "done", "outcome: " + JSON.stringify(model().own_files.outcome));
            model().dismiss_own();
        }
    };

    const search = then => ({
                name: "without effect: the search ends",
                run: () => {
                    const button = top().actions.find(action => action.objectName === "checkupUseless");
                    test.check(button.enabled, "the search cannot start");
                    button.trigger();
                    test.check(model().useless.searching, "the search did not start");
                },
                timeout: 600000,
                until: () => !model().useless.searching,
                then: () => {
                    test.check(model().useless.searched && model().error === "", "search: " + model().error);
                    then();
                },
                delay: 500
            });

    return [set("false"), written,
        {
            name: "without effect: check-up opens",
            run: () => test.app.showSection("checkup"),
            timeout: 60000,
            until: () => model().checked && !model().checking && top().actions.some(action => action.objectName === "checkupUseless")
        },
        search(() => test.check(found().length === 1 && found()[0].other.reason === "default", "findings: " + JSON.stringify(found()))),
        {
            name: "screenshot settings without effect",
            run: () => test.shot("09v-useless"),
            delay: 400
        },
        {
            name: "without effect: the fix is proven and shown",
            run: () => test.findChild(top(), "findingFix").clicked(),
            timeout: 600000,
            until: () => !model().planning,
            then: () => {
                test.check(model().plan.length === 1 && model().plan[0].diff.includes("-  " + option + " = false;"), "plan: " + JSON.stringify(model().plan) + model().error);
                test.check(model().useless.notes.length === 0, "notes: " + model().useless.notes.join());
            },
            delay: 500
        },
        {
            name: "screenshot the fix of a setting without effect",
            run: () => test.shot("09w-useless-fix"),
            delay: 400
        },
        {
            name: "without effect: the review is closed",
            run: () => top().actions[1].trigger(),
            then: () => test.check(model().plan.length === 0, "the plan stays")
        },
        set("true"), written, search(() => {
            test.check(found().length === 0, "a setting with an effect is listed: " + JSON.stringify(found()));
            const text = test.findChild(top(), "checkupPlaceholder").text;
            test.check(["Nothing of this kind", "Nothing to tidy up"].includes(text), "placeholder: " + text);
            top().kind = "";
        })];
}
