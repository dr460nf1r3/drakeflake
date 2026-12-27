.pragma library
.import "../main/helpers.js" as Helpers
.import "../main/kinds.js" as Kinds

function guidedAction(test, name) {
    return test.app.pageStack.items[1].actions.find(action => action.objectName === name);
}

function steps(test) {
    return [
        {
            name: "inputs page",
            run: () => test.app.showSection("inputs"),
            timeout: 120000,
            until: () => test.app.inputsModel.inputs.length > 0 && !test.app.inputsModel.checking,
            then: () => {
                const inputs = test.app.inputsModel.inputs;
                test.log("inputs: " + inputs.map(input => input.name + "=" + (input.check ? input.check.state : "none")).join(", "));
                test.check(inputs.some(input => input.name === "nixpkgs"), "nixpkgs input missing");
                test.check(inputs.every(input => !!input.check || !!input.follows), "an input was not checked");
                if (test.offline) {
                    const checked = inputs.filter(input => !input.follows);
                    test.check(checked.length > 0, "no inputs checked while offline");
                    test.check(checked.every(input => input.check.state === "failed" || input.check.state === "not-checkable"), "offline checks are not failures: " + JSON.stringify(checked.map(input => input.check)));
                    for (const input of checked) {
                        if (input.check.state === "failed")
                            test.check(input.check.error !== "", "failed check without an error");
                        else
                            test.check(input.check.reason !== "", "unpinned check without a reason");
                    }
                }
                test.check(test.app.systemModel.update_lock(["--commit-lock-file"]) !== "", "invalid input name accepted");
            },
            delay: 500
        },
        {
            name: "highlighting follows the desktop theme",
            run: () => {
                test.check(test.app.matchingHighlightTheme("Catppuccin-Mocha-Mauve") === "Catppuccin Mocha", "Catppuccin global theme not matched");
                test.check(test.app.matchingHighlightTheme("org.kde.breezedark.desktop") === "Breeze Dark", "Breeze Dark not matched");
                test.check(test.app.matchingHighlightTheme("org.kde.breeze.desktop") === "", "plain Breeze should fall back to brightness");
                const inputs = test.app.pageStack.items[0];
                if (inputs.toggle)
                    inputs.toggle("home-manager");
            },
            delay: 500
        },
        {
            name: "screenshot inputs",
            run: () => test.shot("09e-inputs")
        },
        {
            name: "preview the update",
            skip: () => test.offline,
            run: () => test.app.pageStack.items[0].showPreview(),
            timeout: 300000,
            until: () => !test.app.inputsModel.previewing && test.app.inputsModel.preview !== null,
            then: () => {
                const preview = test.app.inputsModel.preview;
                const expected = test.app.inputsModel.inputs.filter(input => input.check && input.check.state === "available").map(input => input.name);
                test.check(preview.error === "", "preview: " + preview.error);
                test.check(preview.moved.map(moved => moved.input).sort().join() === expected.sort().join(), "moved inputs: " + JSON.stringify(preview.moved));
                test.check(preview.changes === null, "another host is compared with this machine");
                test.check(test.findChild(test.app.pageStack.items[1], "previewSummary").visible, "no summary on the preview page");
            },
            delay: 500
        },
        {
            name: "screenshot update preview",
            skip: () => test.offline,
            run: () => test.shot("09e-inputs-preview")
        },
        {
            name: "close the update preview",
            skip: () => test.offline,
            run: () => Helpers.popToFirst(test.app.pageStack),
            delay: 500
        },
        {
            name: "guided update starts with the preview",
            skip: () => !test.isPlain || test.offline,
            run: () => test.app.pageStack.items[0].showGuided(),
            timeout: 300000,
            until: () => !test.app.inputsModel.previewing && test.app.inputsModel.preview !== null,
            then: () => {
                const guided = test.app.pageStack.items[1];
                test.check(guided.steps.length === 6, "steps: " + guided.steps.length);
                test.check(guidedAction(test, "guidedStart").visible, "the update cannot start: " + JSON.stringify(test.app.inputsModel.preview));
                test.check(!guidedAction(test, "guidedApply").visible, "a system can be applied before it is built");
            },
            delay: 500
        },
        {
            name: "screenshot guided update",
            skip: () => !test.isPlain || test.offline,
            run: () => test.shot("09e-inputs-guided")
        },
        {
            name: "guided update builds and waits",
            // An apply that built the system leaves nothing to build, so the update cannot start.
            skip: () => !test.isPlain || test.offline || !["", "save"].includes(test.applyMode),
            run: () => guidedAction(test, "guidedStart").trigger(),
            timeout: 120000,
            until: () => !test.app.systemModel.running && ["ready", "failed", "cancelled"].includes(test.app.inputsModel.guided.state),
            then: () => {
                const guided = test.app.inputsModel.guided;
                test.check(guided.state === "ready", "the update stopped: " + JSON.stringify(guided));
                test.check(guided.note !== "", "another host is compared with this machine");
                test.check(!guided.can_put_back, "a lock that stayed can be put back");
                test.check(guidedAction(test, "guidedApply").visible, "the built system cannot be applied");
            },
            delay: 500
        },
        {
            name: "screenshot guided update built",
            skip: () => !test.isPlain || test.offline,
            run: () => test.shot("09e-inputs-guided-built")
        },
        {
            name: "the inputs lead back to the guided update",
            skip: () => !test.isPlain || test.offline || !["", "save"].includes(test.applyMode),
            run: () => {
                test.check(!test.findChild(test.app.pageStack.items[0], "guidedMessage").visible, "the message shows next to its page");
                Helpers.popToFirst(test.app.pageStack);
            },
            delay: 500
        },
        {
            name: "screenshot inputs with a guided update",
            skip: () => !test.isPlain || test.offline || !["", "save"].includes(test.applyMode),
            run: () => {
                const message = test.findChild(test.app.pageStack.items[0], "guidedMessage");
                test.check(message.visible, "the inputs do not tell about the guided update");
                test.shot("09e-inputs-guided-back");
                message.actions.find(action => action.objectName === "guidedShow").trigger();
            },
            until: () => test.app.pageStack.depth === 2,
            then: () => test.check(test.app.inputsModel.guided.state === "ready", "the way back lost the built system"),
            delay: 500
        },
        {
            name: "close the guided update",
            skip: () => !test.isPlain || test.offline,
            run: () => {
                Helpers.popToFirst(test.app.pageStack);
                test.app.inputsModel.guided_start_over();
            },
            until: () => !test.findChild(test.app.pageStack.items[0], "guidedMessage").visible,
            delay: 500
        },
        {
            name: "update an input (Home Manager flake only)",
            skip: () => test.app.systemModel.home_users.length === 0 || test.offline,
            run: () => test.check(test.app.systemModel.update_lock(["home-manager"]) === "", "update did not start"),
            timeout: 300000,
            until: () => !test.app.systemModel.running && test.app.systemModel.last_result !== "",
            then: () => {
                test.check(test.app.systemModel.last_result === Kinds.outcomeOk, "nix flake update failed");
                test.check(test.app.systemModel.lock_updated, "the finished lock update offers no rebuild");
                test.app.showSection("log");
                const log = test.app.pageStack.currentItem;
                const modes = test.app.systemModel.capabilities.rebuild;
                test.check(log.updateRebuildOffered === (modes.includes("switch") || modes.includes("build")), "console rebuild offer misses the capabilities");
                test.app.showSection("inputs");
            },
            delay: 1000
        },
        {
            name: "lock re-read after update",
            skip: () => test.app.systemModel.home_users.length === 0 || test.offline,
            timeout: 120000,
            until: () => !test.app.inputsModel.checking && test.app.inputsModel.inputs.some(input => input.check && input.check.state === "up-to-date"),
            then: () => test.shot("09f-inputs-updated")
        },
        {
            name: "a second update has nothing to do",
            skip: () => test.app.systemModel.home_users.length === 0 || test.offline,
            run: () => {
                test.app.showSection("inputs");
                test.app.pageStack.items[0].update(["home-manager"]);
            },
            timeout: 300000,
            until: () => !test.app.systemModel.running && test.app.systemModel.last_result !== "",
            then: () => {
                test.check(test.app.systemModel.last_result === Kinds.outcomeOk, "page-driven update failed");
                test.check(!test.app.systemModel.lock_updated, "an unchanged lock offers a rebuild");
                test.check(test.app.pageStack.items[0].nothingUpdated, "the page does not say that nothing was updated");
            },
            delay: 1000
        }
    ];
}

function quit(test) {
    const guard = () => test.app.quitGuard;
    return [
        {
            name: "closing while idle asks nothing",
            run: () => {
                test.check(!test.app.systemModel.running, "a run is still active");
                test.check(!guard().dialog.visible, "the quit dialog is open while idle");
            }
        },
        {
            name: "closing during a run asks first",
            run: () => {
                guard().busy = true;
                test.app.close();
            },
            until: () => guard().dialog.visible,
            then: () => {
                test.check(test.app.visible, "the window closed during a run");
                test.check(guard().dialog.title === "Quit while an operation runs?", "the quit dialog has no question: " + guard().dialog.title);
            },
            delay: 600
        },
        {
            name: "screenshot quit dialog",
            run: () => test.shot("09g-quit-dialog")
        },
        {
            name: "keep running keeps the window",
            run: () => guard().keepRunning(),
            until: () => !guard().dialog.visible,
            then: () => {
                test.check(test.app.visible, "Keep running closed the window");
                test.check(!guard().quitting, "Keep running started quitting");
                guard().busy = Qt.binding(() => test.app.systemModel.running);
                test.check(!guard().busy, "the guard no longer follows the run");
            }
        }
    ];
}
