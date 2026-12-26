.pragma library

const GROUPS = "users.users.test.extraGroups";

function top(test) {
    return test.app.pageStack.items[test.app.pageStack.depth - 1];
}

function list(test) {
    return [
        {
            name: "a list starts empty beside the items that are set",
            run: () => test.app.showOption(GROUPS),
            timeout: 300000,
            until: () => test.valueSettled(GROUPS),
            then: () => {
                const page = top(test);
                test.check(page.editText === "", "the field repeats what is set: " + JSON.stringify(page.editText));
                test.check(test.findChild(page, "otherItems").text === "wheel", "set items: " + test.findChild(page, "otherItems").text);
                page.edit("audio");
            },
            delay: 600
        },
        {
            name: "screenshot of a list with set items",
            run: () => test.shot("04c-details-merge")
        },
        {
            name: "a priority that replaces keeps typed and set items",
            run: () => {
                const page = top(test);
                page.changeSettings("typed", "replace");
                test.check(page.editText === "wheel\naudio", "replacing starts with " + JSON.stringify(page.editText));
                page.changeSettings("typed", "");
                test.check(page.editText === "audio", "adding again leaves " + JSON.stringify(page.editText));
                page.stage();
                test.check(page.stageError === "", "stage: " + page.stageError);
                test.check(test.app.changeModel.preview().includes('extraGroups = [ "audio" ];'), "the item that is set was written again");
                test.app.showSection("changes");
            },
            delay: 600
        },
        {
            name: "the change says that it adds",
            run: () => {
                test.check(test.findText(top(test), "stagedChangeValue", "Add audio") !== null, "no row says that audio is added");
                test.shot("04d-changes-merge");
            },
            delay: 400
        },
        {
            name: "the added item is unstaged",
            run: () => test.app.changeModel.unstage("option:" + GROUPS)
        }
    ];
}

function tree(test) {
    const filters = () => test.findChild(test.app.sectionPages.tree, "treeFilters_system");
    let all = 0;

    return [
        {
            name: "the tree shows only what the configuration sets",
            run: () => {
                test.app.treeModel.expand_all();
                all = test.app.treeModel.rowCount();
                test.app.showSection("tree");
                filters().onlyUserToggled(true);
            },
            timeout: 120000,
            until: () => !test.app.treeModel.tree_building && test.app.treeModel.all_open && test.app.treeModel.rowCount() < all,
            then: () => test.check(test.app.treeModel.rowCount() > 0, "the filter keeps nothing"),
            delay: 500
        },
        {
            name: "screenshot filtered tree",
            run: () => {
                test.shot("07c-tree-filtered");
            },
            delay: 400
        },
        {
            name: "the whole tree starts folded again",
            run: () => filters().onlyUserToggled(false),
            timeout: 120000,
            until: () => !test.app.treeModel.tree_building && !test.app.treeModel.all_open
        }
    ];
}
