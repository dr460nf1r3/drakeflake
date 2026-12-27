import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/pages/fleet"

Item {
    id: root

    width: 1100
    height: 900

    FakeFleet {
        id: fakeFleet
    }

    Component {
        id: sheetComponent

        DeploySheet {
            fleet: fakeFleet
        }
    }

    Component {
        id: optionsComponent

        DeployOptions {
            fleet: fakeFleet
            width: Kirigami.Units.gridUnit * 16
        }
    }

    TestCase {
        function init(): void {
            fakeFleet.reset();
        }

        function opened(names: var): var {
            const sheet = createTemporaryObject(sheetComponent, root);
            sheet.show(names);
            tryCompare(sheet, "opened", true);
            return sheet;
        }

        function confirm(sheet: var): var {
            return sheet.customFooterActions.find(each => each.objectName === "deployConfirm");
        }

        function test_theSheetNamesTheNodesAndTheCommand(): void {
            const sheet = opened(["alpha", "gamma"]);

            compare(findChild(sheet.contentItem, "deployNodes").text, "Deploys to: alpha");
            compare(findChild(sheet.contentItem, "deployLeftOut_gamma").text, "Left out: gamma (this machine, use Apply)");
            compare(findChild(sheet.contentItem, "deployCommand").text, "colmena --color never apply --verbose --on alpha switch");
            verify(confirm(sheet).enabled);
            compare(confirm(sheet).text, "Deploy 1 Node");
        }

        function test_anOfflineNodeIsNamedBeforeTheDeploy(): void {
            fakeFleet.nodes = [
                {
                    name: "alpha",
                    reach: "online"
                },
                {
                    name: "beta",
                    reach: "offline"
                }
            ];
            const sheet = opened([]);
            const warning = findChild(sheet.contentItem, "deployOffline");
            verify(warning.visible);
            verify(warning.text.includes("beta"));
            verify(!warning.text.includes("alpha"));

            findChild(sheet.contentItem, "deployGoal").picked("build");
            verify(!warning.visible, "a build needs no node");
            fakeFleet.nodes = [];
        }

        function test_theDeployIsTheMarkedButton(): void {
            const sheet = opened([]);
            verify(sheet.customFooterButton(confirm(sheet)).highlighted);
        }

        function test_aChangedOptionShowsInTheCommand(): void {
            const sheet = opened([]);

            findChild(sheet.contentItem, "deployGoal").picked("dry_activate");
            compare(findChild(sheet.contentItem, "deployCommand").text, "colmena --color never apply --verbose --on alpha,beta dry-activate");
            compare(fakeFleet.calls.length, 0);
        }

        function test_enterInAFieldDoesNotDeploy(): void {
            const sheet = opened(["alpha"]);
            findChild(sheet.contentItem, "deployMore").clicked();
            findChild(sheet.contentItem, "deployNixAdd").clicked();
            const name = findChild(sheet.contentItem, "deployNixName_0");
            verify(!!name, "the new Nix option row exists");

            name.forceActiveFocus();
            keyClick(Qt.Key_M);
            keyClick(Qt.Key_Return);
            keyClick(Qt.Key_Enter);

            compare(fakeFleet.calls.length, 0);
            verify(sheet.opened);
            verify(findChild(sheet.contentItem, "deployCommand").text.indexOf("--nix-option m ") > 0);
        }

        function test_unsavedChangesBlockTheDeploy(): void {
            fakeFleet.unsaved = 2;
            const sheet = opened(["alpha"]);

            verify(findChild(sheet.contentItem, "deployUnsaved").visible);
            verify(!confirm(sheet).enabled);
        }

        function test_aBadOptionBlocksTheDeployAndSaysWhy(): void {
            const sheet = opened(["alpha"]);
            findChild(sheet.contentItem, "deployMore").clicked();
            findChild(sheet.contentItem, "deployNixAdd").clicked();
            const name = findChild(sheet.contentItem, "deployNixName_0");
            name.forceActiveFocus();
            keyClick(Qt.Key_Minus);

            verify(findChild(sheet.contentItem, "deployProblem").visible);
            verify(!confirm(sheet).enabled);
        }

        function test_confirmDeploysAndARefusalKeepsTheSheet(): void {
            fakeFleet.refusal = "There is 1 unsaved change.";
            const sheet = opened(["alpha"]);

            confirm(sheet).trigger();
            compare(fakeFleet.calls.length, 1);
            compare(fakeFleet.calls[0].names, ["alpha"]);
            compare(fakeFleet.calls[0].goal, "switch");
            verify(sheet.opened);
            compare(findChild(sheet.contentItem, "deployProblem").problem, "There is 1 unsaved change.");

            fakeFleet.refusal = "";
            confirm(sheet).trigger();
            compare(fakeFleet.calls.length, 2);
            tryCompare(sheet, "opened", false);
            compare(fakeFleet.remembers.length, 0);
        }

        function test_aNodeOptionMakesItsOwnRunAndIsMarked(): void {
            const sheet = opened([]);
            const own = findChild(sheet.contentItem, "deployOwn_alpha");
            verify(!own.visible);
            verify(!findChild(sheet.contentItem, "deployRuns").visible);

            findChild(sheet.contentItem, "deployChange_alpha").clicked();
            verify(findChild(sheet.contentItem, "deployBuildOn_alpha").visible);
            findChild(sheet.contentItem, "deployBuildOn_alpha").picked("never");

            verify(findChild(sheet.contentItem, "deployOwn_alpha").visible);
            verify(!findChild(sheet.contentItem, "deployOwn_beta").visible);
            verify(findChild(sheet.contentItem, "deployBuildOn_alpha").visible, "the editor stays open after a new plan");
            compare(findChild(sheet.contentItem, "deployRuns").text, "Runs colmena 2 times, once for each set of node options. When a run fails, the later runs do not start.");
            compare(findChild(sheet.contentItem, "deployCommand").text, "colmena --color never apply --verbose --no-build-on-target --on alpha switch\ncolmena --color never apply --verbose --on beta switch");

            findChild(sheet.contentItem, "deployGoal_alpha").picked("test");
            confirm(sheet).trigger();
            compare(fakeFleet.calls[0].nodes, {
                alpha: {
                    build_on_target: "never",
                    goal: "test"
                }
            });
        }

        function test_theFirstNodesMakeAWaveOfTheirOwn(): void {
            const sheet = opened([]);
            const waves = findChild(sheet.contentItem, "deployWaves");
            const beta = findChild(sheet.contentItem, "deployFirst_beta");
            verify(!waves.visible);

            beta.toggle();
            beta.toggled();
            compare(waves.text, "Waves: beta → alpha. A wave starts only when every node of the one before is healthy.");
            verify(waves.visible);

            beta.toggle();
            beta.toggled();
            verify(!waves.visible);
            compare(sheet.draft.canary, []);
        }

        function test_theWaveSizeSplitsTheNodes(): void {
            const sheet = opened([]);
            const size = findChild(sheet.contentItem, "deployWaveSize");
            compare(size.displayText, "all nodes");

            size.increase();
            size.valueModified();
            compare(sheet.draft.wave_size, 1);
            verify(findChild(sheet.contentItem, "deployWaves").text.startsWith("Waves: alpha → beta."));
        }

        function test_oneNodeHasNoFirstWaveToPick(): void {
            const sheet = opened(["alpha"]);
            verify(!findChild(sheet.contentItem, "deployFirst_alpha").visible);
        }

        function test_theSafetyTimerSaysWhichNodesItCovers(): void {
            const sheet = opened(["alpha"]);
            const timer = findChild(sheet.contentItem, "deploy_safety_timer");
            const covered = findChild(sheet.contentItem, "deployGuarded");
            verify(!covered.visible);

            fakeFleet.answer({
                guarded: ["alpha"]
            });
            timer.toggle();
            timer.toggled();
            verify(covered.visible);
            verify(covered.text.startsWith("Safety timer: alpha."));

            fakeFleet.answer({});
            findChild(sheet.contentItem, "deployGoal").picked("boot");
            verify(covered.text.endsWith("so no node uses it."));
        }

        function test_resetReturnsANodeToTheRunWideOptions(): void {
            fakeFleet.remembered = {
                alpha: {
                    goal: "boot"
                }
            };
            const sheet = opened([]);
            verify(findChild(sheet.contentItem, "deployOwn_alpha").visible);
            compare(findChild(sheet.contentItem, "deploySummary_alpha").text, "boot · built here");

            findChild(sheet.contentItem, "deployReset_alpha").clicked();

            verify(!findChild(sheet.contentItem, "deployOwn_alpha").visible);
            compare(findChild(sheet.contentItem, "deployCommand").text, "colmena --color never apply --verbose --on alpha,beta switch");
            sheet.close();
            tryCompare(sheet, "opened", false);
            compare(fakeFleet.remembers.length, 1);
            compare(fakeFleet.remembers[0].nodes, {
                alpha: null
            });
        }

        function test_theSheetOpensWithTheOptionsSavedForThisFlake(): void {
            fakeFleet.defaults = {
                goal: "boot",
                parallel: 3,
                nix_options: []
            };
            fakeFleet.remembered = {
                beta: {
                    gzip: false
                }
            };
            const sheet = opened([]);

            compare(findChild(sheet.contentItem, "deployGoal").currentValue, "boot");
            compare(findChild(sheet.contentItem, "deployParallel").value, 3);
            compare(findChild(sheet.contentItem, "deploySummary_beta").text, "boot · built on the node · no compression");
            verify(findChild(sheet.contentItem, "deployOwn_beta").visible);
        }

        function test_closingRemembersOnlyChangedOptions(): void {
            const untouched = opened(["alpha"]);
            untouched.close();
            tryCompare(untouched, "opened", false);
            compare(fakeFleet.remembers.length, 0);

            const sheet = opened(["alpha"]);
            findChild(sheet.contentItem, "deployGoal").picked("boot");
            sheet.close();
            tryCompare(sheet, "opened", false);
            compare(fakeFleet.remembers.length, 1);
            compare(fakeFleet.remembers[0].options.goal, "boot");
        }

        function test_theNextBootIsNoRememberedChoice(): void {
            const sheet = createTemporaryObject(sheetComponent, root);
            sheet.showForNextBoot(["alpha"]);
            tryCompare(sheet, "opened", true);
            compare(findChild(sheet.contentItem, "deployGoal").currentValue, "boot");
            sheet.close();
            tryCompare(sheet, "opened", false);
            compare(fakeFleet.remembers.length, 0);
        }

        // Neither a remembered switch nor a reboot may restart a service now.
        function test_theNextBootActivatesNoNodeNow(): void {
            fakeFleet.defaults = {
                goal: "switch",
                reboot: true,
                nix_options: []
            };
            fakeFleet.remembered = {
                alpha: {
                    goal: "switch",
                    gzip: false
                }
            };
            const sheet = createTemporaryObject(sheetComponent, root);
            sheet.showForNextBoot([]);
            tryCompare(sheet, "opened", true);

            compare(findChild(sheet.contentItem, "deployCommand").text, "colmena --color never apply --verbose --no-gzip --on alpha boot\ncolmena --color never apply --verbose --on beta boot");
            confirm(sheet).trigger();
            compare(fakeFleet.calls[0].nextBoot, true);

            sheet.show([]);
            verify(findChild(sheet.contentItem, "deployCommand").text.includes("--on alpha switch"));
            confirm(sheet).trigger();
            compare(fakeFleet.calls[1].nextBoot, false);
        }

        function test_aDeployOfAllLeavesOutWhatWasOffline(): void {
            fakeFleet.nodes = [
                {
                    name: "alpha",
                    deployable: true,
                    reach: "online"
                },
                {
                    name: "beta",
                    deployable: true,
                    reach: "offline"
                }
            ];
            const sheet = opened([]);
            compare(sheet.skipped, ["beta"]);
            verify(!sheet.names.includes("beta") && sheet.names.includes("alpha"));
            verify(findChild(sheet.contentItem, "deploySkipped").text.includes("beta"));
            sheet.close();
            compare(opened(["beta"]).names, ["beta"]);

            fakeFleet.nodes = [
                {
                    name: "beta",
                    deployable: true,
                    reach: "offline"
                },
                {
                    name: "gamma",
                    deployable: false,
                    reach: ""
                }
            ];
            compare(opened([]).skipped, []);
            fakeFleet.nodes = [];
        }

        function test_keysAloneHaveNothingToReview(): void {
            const sheet = opened([]);
            const review = sheet.customFooterActions.find(each => each.objectName === "deployReview");
            verify(review.enabled);

            fakeFleet.answer({
                keysOnlyNodes: ["alpha", "beta"]
            });
            findChild(sheet.contentItem, "deployGoal").picked("upload_keys");
            verify(!review.enabled);
            verify(confirm(sheet).enabled);
        }

        function test_theContentIsInsetFromTheDialogEdge(): void {
            const sheet = opened(["alpha"]);
            const label = findChild(sheet.contentItem, "deployNodes");

            verify(label.mapToItem(sheet.contentItem.parent, 0, 0).x >= Kirigami.Units.largeSpacing);
        }

        function test_foldedOptionsSayHowManyDiffer(): void {
            const form = createTemporaryObject(optionsComponent, root);
            const more = findChild(form, "deployMore");
            const rare = findChild(form, "deployRare");
            verify(!rare.visible);
            compare(more.text, "More Options");

            form.set("parallel", 2);
            form.set("gzip", false);
            form.set("reboot", true);
            compare(more.text, "More Options (2 Changed)");

            more.clicked();
            verify(rare.visible);
            compare(more.text, "Fewer Options");
        }

        // A narrow form squeezes the grid, as a large font does in the app.
        function test_noLabelRunsIntoItsField(): void {
            const form = createTemporaryObject(optionsComponent, root);
            const spin = findChild(form, "deployParallel");
            const goal = findChild(form, "deployGoal");
            findChild(form, "deployMore").clicked();
            const label = findChild(form, "deployRare").children.find(child => child.text === "Nodes at once:");
            waitForRendering(form);

            verify(form.labelColumnWidth >= label.implicitWidth);
            verify(label.width >= label.implicitWidth);
            verify(spin.mapToItem(form, 0, 0).x >= label.x + label.implicitWidth);
            compare(goal.x, spin.mapToItem(form, 0, 0).x);
        }

        function test_theOpenSheetFollowsAReadOfTheHive(): void {
            const sheet = opened([]);
            verify(confirm(sheet).enabled);

            fakeFleet.loading = true;
            verify(!confirm(sheet).enabled, "a deploy of the old node list can start");

            fakeFleet.hive.names = ["beta"];
            fakeFleet.loading = false;
            verify(confirm(sheet).enabled);
            compare(findChild(sheet.contentItem, "deployNodes").text, "Deploys to: beta");
        }

        function test_noDeployWhileOneRuns(): void {
            const sheet = opened(["alpha"]);

            fakeFleet.deploying = true;
            verify(!confirm(sheet).enabled);
            fakeFleet.deploying = false;
        }

        name: "DeploySheet"
        when: windowShown
    }
}
