.pragma library
.import "../main/kinds.js" as Kinds

function top(test) {
    return test.app.pageStack.items[test.app.pageStack.depth - 1];
}

function impactAction(test) {
    return test.app.sectionPages.changes.actions.find(action => action.objectName === "checkImpact");
}

function review(test) {
    return [
        {
            name: "changes page",
            run: () => test.app.showSection("changes"),
            delay: 800
        },
        {
            name: "preview",
            run: () => {
                test.shot("09-changes");
                const text = test.app.changeModel.preview();
                test.log("preview:\n" + text);
                test.check(text.indexOf('networking.hostName = lib.mkOverride 90 "selftest-host";') >= 0, "preview misses hostName");
                test.check(text.indexOf("pkgs.hello") >= 0, "preview misses hello");
            }
        },
        {
            name: "preview page",
            run: () => test.app.showPreview(),
            delay: 800
        },
        {
            name: "screenshot preview",
            run: () => test.shot("09b-preview")
        },
        {
            name: "review opens preview",
            run: () => {
                test.app.showSection("changes");
                const actions = test.app.sectionPages.changes.actions;
                const review = actions.find(action => action.objectName === "reviewApplyAction");
                test.check(!!review, "no Review and Apply action");
                review.trigger();
            },
            until: () => top(test).isPreview === true,
            then: () => {
                test.check(top(test).mode === "switch", "the review starts with " + top(test).mode);
                const offered = top(test).modes.map(mode => mode.value);
                test.check(offered.sort().join() === test.app.systemModel.capabilities.apply.slice().sort().join(), "the review offers " + offered);
                test.shot("09d-review");
            },
            skip: () => {
                const page = test.app.sectionPages.changes;
                if (!page)
                    return true;
                const review = page.actions.find(action => action.objectName === "reviewApplyAction");
                return !review || !review.enabled;
            },
            delay: 800
        },
        {
            name: "the review closes",
            skip: () => top(test).isPreview !== true,
            run: () => test.app.pageStack.pop(),
            delay: 300
        },
        {
            name: "impact of the staged changes",
            run: () => impactAction(test).trigger(),
            timeout: 300000,
            until: () => !test.app.systemModel.running && !["none", "running"].includes(test.app.changeModel.impact.state),
            then: () => {
                const impact = test.app.changeModel.impact;
                test.check(impact.state === "compared", "the check stopped: " + JSON.stringify(impact));
                test.check(!impact.old, "a new result is old");
                const found = impact.report.impact;
                test.check(found.firewall.opened[0] === "443/tcp" && found.firewall.closed[0] === "80/tcp", "ports: " + JSON.stringify(found.firewall));
                test.check(found.units.restart.join() === "web.service", "restarts: " + found.units.restart);
                test.check(found.packages.map(entry => entry.name).join() === "git,hello,nano", "packages: " + JSON.stringify(found.packages));
                const name = impact.report.settings.find(setting => setting.name === "networking.hostName");
                test.check(name && name.before !== name.after && name.after.includes("selftest-host"), "settings: " + JSON.stringify(impact.report.settings));
                test.check(test.app.changeModel.count > 0, "the check saved the changes");
            },
            delay: 800
        },
        {
            name: "screenshot impact",
            run: () => test.shot("09p-impact")
        },
        {
            name: "a further change makes the impact old",
            run: () => test.app.changeModel.stage_package("tree", true),
            until: () => test.app.changeModel.impact.old,
            then: () => {
                test.check(test.findChild(top(test), "impactOld").visible, "the page does not say that the result is old");
                test.app.changeModel.stage_package("tree", false);
                test.check(!test.app.changeModel.impact.old, "the result still fits the changes");
                test.app.pageStack.pop();
            },
            delay: 400
        },
        {
            name: "safety timer question",
            run: () => {
                const timer = test.findChild(test.app.contentItem, "safetyTimer");
                timer.until = Date.now() / 1000 + 118;
                test.check(timer.dialog.visible, "no question");
            },
            delay: 600
        },
        {
            name: "screenshot safety timer",
            run: () => test.shot("09o-safety-timer"),
            delay: 400
        },
        {
            name: "safety timer closes without a run",
            run: () => {
                const timer = test.findChild(test.app.contentItem, "safetyTimer");
                timer.until = Qt.binding(() => timer.system.guard_until);
            },
            until: () => !test.findChild(test.app.contentItem, "safetyTimer").dialog.visible
        },
        {
            name: "configured view",
            run: () => {
                const before = test.app.optionModel.total;
                test.app.showSection("configured");
                test.app.configuredModel.search("");
                test.check(test.app.optionModel.total === before, "configured search changed the Options view");
            },
            timeout: 900000,
            until: () => test.app.configuredModel.values_ready && test.app.configuredModel.total > 0,
            delay: 800
        },
        {
            name: "screenshot configured",
            run: () => {
                test.log("configured matches: " + test.app.configuredModel.total);
                test.app.configuredModel.search("");
            },
            delay: 600
        },
        {
            name: "screenshot configured 2",
            run: () => test.shot("09c-configured")
        }
    ];
}

function apply(test) {
    return [
        {
            name: "apply",
            skip: () => test.applyMode === "",
            run: () => {
                test.log("applying with mode " + test.applyMode);
                test.app.showSection("changes");
                test.app.startApply(test.applyMode);
            },
            timeout: 1800000,
            until: () => !test.app.systemModel.running && test.app.systemModel.last_result !== "" && test.app.systemModel.target_ready
        },
        {
            name: "a save stays on its page",
            skip: () => test.applyMode !== "save",
            run: () => {
                test.check(test.app.section === "changes", "a save opened " + test.app.section);
                const page = test.app.sectionPages.changes;
                test.check(["unappliedMessage", "saveOutcome"].some(name => test.findChild(page, name).visible), "the page does not say how the save ended");

                test.shot("12b-saved");

                if (!test.app.systemModel.capabilities.native)
                    return;
                test.check(test.app.systemModel.unapplied === "saved", "the save counts as applied: " + test.app.systemModel.unapplied);
                test.check(test.findChild(page, "nothingStaged").unapplied, "the page looks as if everything was applied");
            }
        },
        {
            name: "the console has the output",
            skip: () => test.applyMode === "",
            run: () => test.app.showSection("log"),
            delay: 600
        },
        {
            name: "split layout written",
            skip: () => test.applyMode === "",
            then: () => {
                test.log("files after save:\n" + test.app.changeModel.preview().split("\n").filter(l => l.startsWith("### ")).join("\n"));
                test.check(test.app.changeModel.preview().indexOf("### drakeflake/services/openssh.nix") >= 0, "default layout does not split by area and module");
                if (test.app.systemModel.home_users.length > 0)
                    test.check(test.app.changeModel.preview().indexOf("### drakeflake/home-manager/alice/programs/git.nix") >= 0, "Home Manager settings do not follow the layout");
            },
            timeout: 120000,
            until: () => test.app.changeModel.preview().indexOf("### ") >= 0
        },
        {
            name: "apply result",
            skip: () => test.applyMode === "",
            then: () => {
                test.shot("12-log");
                test.log("log:\n" + test.app.consoleModel.log_text());
                test.check(test.app.systemModel.last_result === Kinds.outcomeOk, "apply failed");
                test.checkCommitted();
            },
            timeout: 10000,
            until: () => test.app.changeModel.count === 0
        },
        {
            name: "managed after apply",
            skip: () => test.applyMode === "",
            run: () => {
                test.check(test.app.changeModel.managed_count === test.savedCount, "managed count " + test.app.changeModel.managed_count);
                test.check(test.app.changeModel.option_state("networking.hostName") === "managed", "hostName not managed");
                test.app.showSection("changes");
            },
            delay: 1000
        },
        {
            name: "values updated after apply",
            skip: () => test.applyMode === "",
            timeout: 600000,
            until: () => test.details("networking.hostName").userFiles.some(file => file.indexOf("drakeflake") >= 0),
            then: () => {
                const info = test.details("networking.hostName");
                test.log("hostName after apply = " + info.valueDisplay + " from " + JSON.stringify(info.userFiles));
                test.check(info.valueDisplay.indexOf("selftest-host") >= 0, "hostName after apply is " + info.valueDisplay);
            }
        },
        {
            name: "screenshot managed",
            skip: () => test.applyMode === "",
            run: () => test.shot("13-managed")
        },
        {
            name: "a staged removal is not offered again",
            skip: () => test.applyMode === "",
            run: () => {
                const changes = test.app.changeModel;
                const isRemoved = () => changes.managed_list().find(row => row.kind === "package" && row.name === "hello").removed;
                test.check(!isRemoved(), "hello counts as removed");
                changes.stage_package_in("hello", false, "");
                test.check(isRemoved(), "the removal of hello is still offered");
                changes.unstage("package:hello");
                test.check(changes.count === 0, "the removal stayed staged");
            }
        },
        {
            name: "history after save",
            skip: () => test.applyMode === "",
            run: () => {
                test.app.showSection("history");
                test.app.generationsModel.load_history();
            },
            until: () => !test.app.generationsModel.history_loading,
            then: () => {
                const entries = test.app.generationsModel.history;
                test.log("history entries: " + entries.length);
            },
            delay: 800
        },
        {
            name: "screenshot history",
            skip: () => test.applyMode === "",
            run: () => test.shot("13b-history")
        }
    ];
}
