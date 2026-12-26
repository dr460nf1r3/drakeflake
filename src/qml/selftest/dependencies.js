.pragma library
.import "../pages/installed/dependencies.js" as Dependencies

const hello = {
    name: "hello",
    old: [],
    new: ["2.12.2"]
};

function top(test) {
    return test.app.pageStack.items[test.app.pageStack.depth - 1];
}

function model(test) {
    return test.app.dependenciesModel;
}

function row(test, index) {
    return test.findChild(top(test), "dependencyTree").itemAtIndex(index);
}

function names(test) {
    return Array.from({
        length: model(test).count
    }, (none, index) => row(test, index)?.name).join();
}

function click(test, index, name) {
    test.findChild(row(test, index), name).clicked();
}

function pick(test, way) {
    test.findChild(top(test), "dependencyDirection").picked(way);
}

function unchecked(test) {
    return [
        {
            name: "the new system has no tree before the impact check",
            run: () => {
                test.app.showSection("changes");
                Dependencies.showStaged(test.app, hello);
            },
            delay: 600,
            then: () => {
                test.check(model(test).status === "unchecked", "status: " + model(test).status);
                test.check(test.findChild(top(test), "dependencyPlaceholder").visible, "nothing says what is missing");
            }
        },
        {
            name: "screenshot dependencies before the check",
            run: () => test.shot("09q-dependencies-unchecked"),
            delay: 300
        }
    ];
}

// The systems of the impact check are recorded, so the tree is the same on every machine.
function newSystem(test) {
    return [
        {
            name: "the impact report opens again",
            run: () => {
                test.app.showSection("changes");
                test.app.sectionPages.changes.actions.find(action => action.objectName === "checkImpact").trigger();
            },
            until: () => test.findChild(top(test), "impactWhy") !== null,
            delay: 400
        },
        {
            name: "a new package says why it is there",
            run: () => {
                const heading = test.findChild(top(test), "impactAllPackages").parent;
                const change = Array.from(heading.children).find(child => child.objectName === "impactPackage" && child.name === "hello");
                test.findChild(change, "impactWhy").clicked();
            },
            until: () => names(test) === "hello,system-path,nixos-system-testhost",
            then: () => test.check(model(test).uses(row(test, 1).path).option === "environment.systemPackages", "no option for " + row(test, 1).path),
            delay: 400
        },
        {
            name: "a row shows its actions",
            run: () => test.findChild(top(test), "dependencyTree").currentIndex = 1,
            until: () => test.findChild(row(test, 1), "dependencyOption")?.visible === true,
            delay: 400
        },
        {
            name: "screenshot needed by",
            run: () => test.shot("09q-dependencies-users"),
            delay: 300
        },
        {
            name: "the tree of the packages of the system goes down",
            run: () => {
                click(test, 1, "dependencyStart");
                pick(test, "needs");
            },
            until: () => names(test) === "system-path,git,hello"
        },
        {
            name: "a row reads its children when it opens",
            run: () => row(test, 1).clicked(),
            until: () => names(test) === "system-path,git,glibc,hello"
        },
        {
            name: "a package that another row has is marked",
            run: () => row(test, 3).clicked(),
            until: () => names(test) === "system-path,git,glibc,hello,glibc",
            then: () => test.check(row(test, 4).again && !row(test, 2).again, "the second glibc is not marked"),
            delay: 300
        },
        {
            name: "Nix names the file with the reference",
            run: () => test.findChild(top(test), "dependencyTree").currentIndex = 4,
            until: () => test.findChild(row(test, 4), "dependencyWhichFile") !== null,
            then: () => click(test, 4, "dependencyWhichFile")
        },
        {
            name: "the file is shown below the row",
            until: () => row(test, 4).evidence === "found",
            then: () => {
                test.check(row(test, 4).evidence_text.includes("bin/hello"), "evidence: " + row(test, 4).evidence_text);
                test.findChild(top(test), "dependencyTree").currentIndex = 2;
            },
            delay: 300
        },
        {
            name: "a question without an answer keeps the tree",
            run: () => click(test, 2, "dependencyWhichFile"),
            until: () => row(test, 2).evidence === "failed",
            then: () => {
                test.check(test.findChild(row(test, 2), "evidenceError").visible, "no reason");
                test.check(model(test).count === 5, "the tree changed");
            },
            delay: 400
        },
        {
            name: "screenshot which file",
            run: () => test.shot("09q-dependencies-needs"),
            delay: 300
        },
        {
            name: "what two packages share stands below their user",
            run: () => test.findChild(top(test), "dependencyKept").toggle(),
            then: () => test.findChild(top(test), "dependencyKept").toggled(),
            delay: 300
        },
        {
            name: "each package is there once",
            until: () => names(test) === "system-path,git,glibc,hello",
            then: () => test.check(row(test, 2).depth === 1 && row(test, 1).next === 0, "glibc is not directly below system-path"),
            delay: 300
        },
        {
            name: "screenshot only needed by this",
            run: () => test.shot("09q-dependencies-kept"),
            delay: 300
        }
    ];
}

// The first closed row with several children, or -1.
function forkBelow(test) {
    return Array.from({
        length: model(test).count
    }, (none, index) => row(test, index)).findIndex(item => item !== null && !item.open && item.next > 1);
}

function installed(test) {
    // A build sandbox runs no NixOS.
    const isMissing = () => test.app.installedModel.error !== "";

    return [
        {
            name: "an installed package opens its tree",
            skip: isMissing,
            run: () => {
                const page = test.app.sectionPages.installed;
                test.app.showSection("installed");
                page.searchFor("systemd");
                page.openPath = page.found.rows.find(entry => entry.name === "systemd" && entry.output === "").path;
            },
            until: () => test.findChild(test.app.sectionPages.installed, "showDependencies") !== null,
            then: () => test.findChild(test.app.sectionPages.installed, "showDependencies").clicked(),
            delay: 500
        },
        {
            name: "the tree of the running system goes down",
            skip: isMissing,
            until: () => model(test).status === "ready" && row(test, 0)?.name === "systemd",
            then: () => {
                test.check(row(test, 0).open, "the package itself is closed");
                pick(test, "needs");
            },
            delay: 300
        },
        {
            name: "a row in the tree of the running system opens",
            skip: isMissing,
            until: () => forkBelow(test) > 0,
            then: () => {
                const before = model(test).count;
                row(test, forkBelow(test)).clicked();
                test.check(model(test).count > before, "no row came in");
            },
            delay: 300
        },
        {
            name: "the installed page is clean again",
            run: () => {
                test.app.showSection("installed");
                const page = test.app.sectionPages.installed;
                page.searchFor("");
                page.openPath = "";
            }
        }
    ];
}
