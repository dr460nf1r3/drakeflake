.pragma library

const HASH = "sha256-m3Rndw0rnTBLhs15KqokzIOWuYl6aoPqEu2MHWpXRCs=";

function steps(test) {
    const model = () => test.app.customiseModel;
    const page = () => test.app.pageStack.currentItem;
    const find = name => test.findChild(page(), name);
    const part = name => test.findChild(find("sourceChanges"), name);
    const ready = attr => model().attr === attr && model().job === "" && (model().info !== null || model().error !== "");
    const customise = attr => {
        test.app.showPackage(attr);
        find("packageTabs").picked("customise");
    };
    const readPatch = url => {
        page().customising.picked = "build";
        find("patchUrl").text = url;
        find("patchDownload").clicked();
    };
    const online = list => list.map(step => Object.assign({
                skip: () => test.offline
            }, step));

    return online([
        {
            name: "a package of GitHub offers another version",
            run: () => {
                test.stagedBefore = test.app.changeModel.count;
                customise("btop");
            },
            timeout: 120000,
            until: () => ready("btop"),
            then: () => {
                test.check(model().error === "", "btop: " + model().error);
                page().customising.picked = "source";
            },
            delay: 500
        },
        {
            name: "its tags are listed",
            run: () => {
                test.check(!part("sourceRefusal").visible, "refused: " + part("sourceRefusal").text);
                test.check(part("sourcePresent").text.includes("github.com/aristocratos/btop"), "present: " + part("sourcePresent").text);
                part("sourceFind").clicked();
            },
            until: () => model().job === "" && (model().versions.length > 0 || model().error !== ""),
            then: () => {
                const versions = model().versions.map(found => found.version).join(" ");
                test.check(versions === "9.1.0 9.1.0-rc1 9.0.12 1.4.7", "versions: " + versions + " " + model().error);
            }
        },
        {
            name: "a tag that does not exist changes nothing",
            run: () => {
                part("sourceVersion").text = "v8.8.8";
                part("sourceDownload").clicked();
            },
            until: () => model().job === "" && model().error !== "",
            then: () => {
                test.check(model().error.includes("404"), "error: " + model().error);
                test.check(model().draft.source === null && !model().changed, "a source is there: " + JSON.stringify(model().draft));
            },
            delay: 500
        },
        {
            name: "screenshot missing tag",
            run: () => test.shot("09s-source-missing")
        },
        {
            name: "a newer version is downloaded",
            run: () => {
                part("sourceVersions").choose("v9.1.0");
                part("sourceDownload").clicked();
            },
            until: () => model().job === "" && (model().draft.source !== null || model().error !== ""),
            then: () => {
                const text = part("sourceChosen").text;
                test.check(model().error === "", "download: " + model().error);
                test.check(text.includes("archive/refs/tags/v9.1.0.tar.gz") && text.includes(HASH), "shown: " + text);
                test.check(test.app.changeModel.count === test.stagedBefore, "the download staged a change");
            },
            delay: 600
        },
        {
            name: "screenshot newer version",
            run: () => test.shot("09s-source-version")
        },
        {
            name: "a pull request of the project is a patch",
            run: () => readPatch("https://github.com/aristocratos/btop/pull/1234"),
            until: () => model().job === "" && (model().error !== "" || find("buildChanges").patchSheet.opened),
            then: () => {
                test.check(model().error === "", "pull request: " + model().error);
                const sheet = find("buildChanges").patchSheet.contentItem;
                const pull = test.findChild(sheet, "patchPull");
                test.check(pull.text.includes("#1234") && test.shownAsPlainText(pull), "pull request: " + pull.text);
                test.check(!test.findChild(sheet, "patchForeign").visible, "the own project is called foreign");
            },
            delay: 600
        },
        {
            name: "screenshot patch of a pull request",
            run: () => test.shot("09s-source-pull")
        },
        {
            name: "the patch is named after the pull request",
            run: () => model().take_patch(),
            until: () => !find("buildChanges").patchSheet.visible,
            then: () => test.check(model().draft.patches[0].name === "btop-1234.patch", "patches: " + JSON.stringify(model().draft.patches))
        },
        {
            name: "a pull request of nixpkgs is no patch",
            run: () => readPatch("https://github.com/NixOS/nixpkgs/pull/605218"),
            until: () => model().job === "" && model().error !== "",
            then: () => {
                test.check(model().draft.patches.length === 1, "a recipe became a patch");
                find("customiseError").actions[0].trigger();
            }
        },
        {
            name: "it leads to the package of the pull request",
            until: () => page().pinSheet.opened,
            then: () => test.check(page().pinSheet.attr === "btop" && page().pinSheet.source === "pull:605218", "sheet: " + page().pinSheet.attr + " " + page().pinSheet.source),
            delay: 500
        },
        {
            name: "screenshot pull request of nixpkgs",
            run: () => test.shot("09s-source-pin")
        },
        {
            name: "the version is staged after the check",
            run: () => {
                page().pinSheet.close();
                model().dismiss();
                page().actions.find(action => action.objectName === "customiseStage").trigger();
            },
            timeout: 120000,
            until: () => model().job === "" && (test.app.changeModel.count === test.stagedBefore + 1 || model().error !== ""),
            then: () => {
                test.check(model().error === "", "check: " + model().error);
                const preview = test.app.changeModel.preview();
                test.check(preview.includes("9.1.0") && preview.includes(HASH), "the preview has no source: " + preview);
                test.app.showSection("changes");
            },
            delay: 600
        },
        {
            name: "screenshot staged version",
            run: () => test.shot("09s-source-staged")
        },
        {
            name: "the package shows as customised",
            run: () => test.app.showPackage("btop"),
            until: () => find("packageCustomised") !== null,
            then: () => {
                test.check(find("packageCustomised").visible, "the package has no tag");
                test.app.changeModel.unstage("custom:btop");
                test.check(test.app.changeModel.count === test.stagedBefore, "changes are left: " + test.app.changeModel.count);
            }
        },
        {
            name: "a package with a second hash is refused",
            run: () => customise("ripgrep"),
            timeout: 120000,
            until: () => ready("ripgrep"),
            then: () => {
                test.check(model().error === "", "ripgrep: " + model().error);
                page().customising.picked = "source";
            },
            delay: 500
        },
        {
            name: "the reason names the hash",
            run: () => {
                test.check(part("sourceRefusal").visible && part("sourceRefusal").text.includes("cargoDeps"), "reason: " + part("sourceRefusal").text);
                test.check(!part("sourceVersion").visible, "a version can be typed");
                test.shot("09s-source-refused");
            },
            delay: 300
        },
        {
            name: "back to the packages",
            run: () => test.app.showSection("packages")
        }
    ]);
}
