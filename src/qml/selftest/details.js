.pragma library

function steps(test) {
    const page = () => test.app.pageStack.currentItem;
    const find = name => test.findChild(page(), name);
    const pick = name => find("packageTabs").picked(name);
    const tree = () => test.app.dependenciesModel;

    return [
        {
            name: "a package opens with what it is",
            run: () => test.app.showPackage("git"),
            timeout: 120000,
            until: () => test.app.packageModel.details("git").state === "ready",
            then: () => {
                const facts = find("packageFacts");
                test.check(page().tab === "about" && find("definedIn").visible, "the details start with " + page().tab);
                test.check(facts.text.includes("GPL-2.0") && test.shownAsPlainText(facts), "the line below the name: " + facts.text);
                test.check(!find("addPackage").here.enabled && find("addPackage").otherChannel.enabled, "an installed package can be added again");
            },
            delay: 600
        },
        {
            name: "screenshot what a package is",
            run: () => test.shot("08g-details-about"),
            delay: 300
        },
        {
            name: "a package is customised in its details",
            run: () => pick("customise"),
            timeout: 120000,
            until: () => test.app.customiseModel.attr === "git" && test.app.customiseModel.job === "",
            then: () => {
                test.check(test.app.customiseModel.error === "", "arguments: " + test.app.customiseModel.error);
                test.check(find("packageDetails").count > 0 && !find("definedIn").visible, "the arguments are not in the tab");
                test.check(page().actions.find(action => action.objectName === "customiseStage").visible, "nothing stages the package");
                test.check(test.app.pageStack.depth === 2, "columns: " + test.app.pageStack.depth);
            },
            delay: 800
        },
        {
            name: "screenshot a package in its Customise tab",
            run: () => test.shot("08g-details-customise"),
            delay: 300
        },
        {
            // A build sandbox runs no NixOS.
            name: "a package says why it is here",
            run: () => pick("why"),
            timeout: 120000,
            until: () => tree().wanted === "git" && (tree().status !== "waiting" || test.app.installedModel.error !== ""),
            then: () => {
                const rows = find("packageDetails").count;
                test.check(find("dependencyPlaceholder").visible === (tree().status !== "ready"), "message with the tree: " + tree().status);
                test.check(tree().status !== "ready" || rows > 0, "the tree has no rows");
                test.check(!page().actions.find(action => action.objectName === "customiseStage").visible, "the package can be staged from this tab");
                test.check(test.app.pageStack.depth === 2, "columns: " + test.app.pageStack.depth);
            },
            delay: 800
        },
        {
            name: "screenshot why a package is here",
            run: () => test.shot("08g-details-why"),
            delay: 300
        },
        {
            name: "another package starts with what it is",
            run: () => {
                test.app.showPackage("hello");
                test.check(page().tab === "about" && page().attr === "hello", "tab: " + page().tab);
                test.app.showSection("packages");
            }
        }
    ];
}
