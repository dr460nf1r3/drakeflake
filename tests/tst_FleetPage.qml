import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    width: 1300
    height: 800

    FakeModel {
        id: fakeFleet

        property bool available: true
        property bool loading: false
        property string problem: ""
        property string message: ""
        property string version: "0.6.0"
        property bool checking: false
        property string status_message: ""
        property bool comparing: false
        property string compare_message: ""
        property int compareCalls: 0
        property int cancelCalls: 0
        property string compareRefusal: ""
        property int checkAllCalls: 0
        property var checkedNodes: []
        property bool deploying: false
        property string deploy_result: ""
        property var deployPlans: []
        property var rollback: fakeFleet.like("rollback", {
            node: "",
            running: false,
            result: "",
            detail: ""
        })
        property var rollbackCalls: []
        property var settings: fakeFleet.like("settings", {
            deploy: {}
        })
        property var nodes: fakeFleet.like("nodes", [
            {
                name: "alpha",
                target: "root@192.0.2.11",
                tags: ["edge", "web"],
                system: "x86_64-linux",
                this_machine: false,
                build_on_target: false,
                keys: ["web.env"],
                disks: ["/dev/vda"],
                checkable: true,
                deployable: true,
                health: "unhealthy",
                health_reasons: [
                    {
                        reason: "new_failed_units",
                        detail: "nginx.service"
                    }
                ],
                rollback: {
                    target: "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-test",
                    goal: "switch",
                    recorded_at: 1766300000
                }
            },
            {
                name: "beta",
                target: "deploy@192.0.2.12:2222",
                tags: ["db"],
                system: "x86_64-linux",
                this_machine: false,
                build_on_target: true,
                keys: [],
                disks: [],
                checkable: true,
                deployable: true
            },
            {
                name: "gamma",
                target: "",
                tags: ["web"],
                system: "x86_64-linux",
                this_machine: false,
                build_on_target: false,
                keys: [],
                disks: []
            }
        ])

        function deploy_rules(options: var, change: var): var {
            return fakeFleet.like("deploy_rules", {
                implied: {},
                keys_only: false
            });
        }

        function deploy_defaults(): var {
            return fakeFleet.like("deploy_defaults", fakeFleet.settings.deploy || {});
        }

        function deploy_plan(names: var, options: var, nodes: var): var {
            // push does not notify, so the sheet's binding does not loop on the record.
            fakeFleet.deployPlans.push(names);
            return fakeFleet.like("deploy_plan", {
                nodes: names,
                left_out: [],
                command: "colmena apply",
                error: "",
                unsaved: 0
            });
        }

        function check_all(): string {
            fakeFleet.checkAllCalls += 1;
            return "";
        }

        function compare(): string {
            fakeFleet.compareCalls += 1;
            return fakeFleet.compareRefusal;
        }

        function cancel_compare(): void {
            fakeFleet.cancelCalls += 1;
        }

        function clear_review(): void {
        }

        function cancel_review(): void {
        }

        function roll_back(name: string, target: string): string {
            fakeFleet.rollbackCalls = fakeFleet.rollbackCalls.concat([name + " " + target]);
            return "";
        }

        function check_node(name: string): string {
            fakeFleet.checkedNodes = fakeFleet.checkedNodes.concat([name]);
            return name === "beta" ? "colmena is missing" : "";
        }

        of: "FleetModel"
        helpers: ["compareCalls", "cancelCalls", "compareRefusal", "checkAllCalls", "checkedNodes", "deployPlans", "rollbackCalls"]
    }

    FakeApp {
        id: fakeApp

        fleetModel: fakeFleet
    }

    Component {
        id: pageComponent

        FleetPage {
            anchors.fill: parent
            app: fakeApp
        }
    }

    TestCase {
        function text(page: var, node: string, label: string): string {
            const found = findChild(findChild(page, "fleetRow_" + node), label);
            return found ? found.text : "";
        }

        function test_everyNodeGetsARowWithItsTargetAndFacts(): void {
            const page = createTemporaryObject(pageComponent, root);
            verify(!!page, "FleetPage exists");
            waitForRendering(page);
            compare(text(page, "alpha", "nodeTarget"), "root@192.0.2.11");
            compare(text(page, "beta", "nodeTarget"), "deploy@192.0.2.12:2222");
            compare(text(page, "gamma", "nodeTarget"), "local only");
            verify(text(page, "beta", "nodeFacts").indexOf("builds on the node") >= 0, "beta facts " + text(page, "beta", "nodeFacts"));
        }

        function action(page: var, name: string): var {
            return page.actions.find(each => each.objectName === name);
        }

        function test_onlyDeployableNodesOutOfSyncAreSelected(): void {
            const page = createTemporaryObject(pageComponent, root);
            const select = action(page, "fleetSelectPending");
            verify(!select.visible, "nothing is out of sync yet");

            const node = (name, inSync, deployable) => ({
                        name: name,
                        target: "",
                        in_sync: inSync,
                        deployable: deployable
                    });
            const before = fakeFleet.nodes;
            fakeFleet.nodes = [node("one", "no", true), node("two", "same", true), node("three", "no", false), node("four", "yes", true)];
            verify(select.visible);
            select.trigger();
            compare(page.selected, ["one"]);
            fakeFleet.nodes = before;
        }

        function test_checkAllAsksTheModel(): void {
            const page = createTemporaryObject(pageComponent, root);
            const checkAll = action(page, "fleetCheckAll");
            fakeFleet.checkAllCalls = 0;

            verify(checkAll.enabled);
            checkAll.trigger();
            compare(fakeFleet.checkAllCalls, 1);

            fakeFleet.checking = true;
            verify(!checkAll.enabled);
            compare(checkAll.text, "Checking…");
            fakeFleet.checking = false;
        }

        function test_compareAsksTheModelAndCanBeCancelled(): void {
            const page = createTemporaryObject(pageComponent, root);
            const start = action(page, "fleetCompare");
            const cancel = action(page, "fleetCompareCancel");
            fakeFleet.compareCalls = 0;
            fakeFleet.cancelCalls = 0;

            verify(start.enabled);
            verify(!cancel.visible);
            start.trigger();
            compare(fakeFleet.compareCalls, 1);

            fakeFleet.comparing = true;
            verify(!start.enabled);
            compare(start.text, "Comparing…");
            verify(cancel.visible);
            cancel.trigger();
            compare(fakeFleet.cancelCalls, 1);
            fakeFleet.comparing = false;
        }

        function test_aRefusedComparisonShowsWhy(): void {
            const page = createTemporaryObject(pageComponent, root);
            waitForRendering(page);
            const banner = findChild(page, "fleetCompareProblem");
            fakeFleet.compareRefusal = "no system is loaded";

            verify(!banner.visible);
            action(page, "fleetCompare").trigger();
            verify(banner.visible);
            compare(banner.text, "<span>no system is loaded</span>");
            fakeFleet.compareRefusal = "";
        }

        function test_aRefusedCheckShowsWhy(): void {
            const page = createTemporaryObject(pageComponent, root);
            waitForRendering(page);
            const banner = findChild(page, "fleetStatusProblem");

            verify(!banner.visible);
            findChild(findChild(page, "fleetRow_beta"), "nodeCheck").clicked();
            compare(fakeFleet.checkedNodes[fakeFleet.checkedNodes.length - 1], "beta");
            verify(banner.visible);
            compare(banner.text, "<span>colmena is missing</span>");
        }

        function test_theModelStatusMessageShows(): void {
            const page = createTemporaryObject(pageComponent, root);
            waitForRendering(page);

            fakeFleet.status_message = "colmena exited with code 1";
            verify(findChild(page, "fleetStatusProblem").visible);
            fakeFleet.status_message = "";
            verify(!findChild(page, "fleetStatusProblem").visible);
        }

        // The page lives as long as the app, so another flake must not get the state of the last one.
        function test_anotherFlakeStartsWithACleanPage(): void {
            const settings = fakeFleet.settings;
            const load = folder => fakeFleet.settings = {
                    deploy: {},
                    flake: folder
                };
            load("/flakes/one");
            const page = createTemporaryObject(pageComponent, root);
            waitForRendering(page);
            const search = findChild(page, "fleetSearch");
            page.toggle("alpha", true);
            page.toggleDetails("alpha");
            page.tag = "web";
            search.text = "al";
            search.textEdited();
            page.checkError = "colmena is missing";
            page.remoteRefusal = {
                node: "alpha",
                text: "no terminal"
            };

            load("");
            load("/flakes/one");
            compare(page.selected, ["alpha"], "a reload of the same flake dropped the selection");
            compare(page.query, "al");

            load("");
            load("/flakes/two");
            const found = {
                selected: page.selected,
                expanded: page.expanded,
                tag: page.tag,
                query: page.query,
                field: search.text,
                error: page.checkError,
                refusal: page.remoteRefusal
            };
            fakeFleet.settings = settings;
            compare(found, {
                selected: [],
                expanded: {},
                tag: "",
                query: "",
                field: "",
                error: "",
                refusal: {}
            });
        }

        function test_aNodeWithoutTargetHasNoCheckButton(): void {
            const page = createTemporaryObject(pageComponent, root);
            waitForRendering(page);

            verify(!findChild(findChild(page, "fleetRow_gamma"), "nodeCheck").visible);
        }

        function test_checkedRowsAreWhatTheDeploySheetGets(): void {
            const page = createTemporaryObject(pageComponent, root);
            waitForRendering(page);
            const deploy = action(page, "fleetDeploy");
            const alpha = findChild(findChild(page, "fleetRow_alpha"), "nodeSelect");

            verify(deploy.enabled);
            compare(deploy.text, "Deploy…");
            verify(!findChild(findChild(page, "fleetRow_gamma"), "nodeSelect").enabled);

            alpha.toggle();
            alpha.toggled();
            compare(page.selected, ["alpha"]);
            compare(deploy.text, "Deploy 1…");
            verify(alpha.checked);

            fakeFleet.deployPlans = [];
            deploy.trigger();
            tryVerify(() => fakeFleet.deployPlans.length > 0);
            compare(fakeFleet.deployPlans[fakeFleet.deployPlans.length - 1], ["alpha"]);
        }

        function test_aSelectionThatCannotBeDeployedNeverMeansEveryNode_data(): var {
            return [
                {
                    tag: "does not evaluate",
                    keep: true
                },
                {
                    tag: "left the hive",
                    keep: false
                }
            ];
        }

        function test_aSelectionThatCannotBeDeployedNeverMeansEveryNode(data: var): void {
            const nodes = fakeFleet.nodes;
            const page = createTemporaryObject(pageComponent, root);
            waitForRendering(page);
            const deploy = action(page, "fleetDeploy");
            page.toggle("alpha", true);

            const broken = Object.assign({}, nodes[0], {
                deployable: false
            });
            fakeFleet.nodes = (data.keep ? [broken] : []).concat(nodes.slice(1));
            fakeFleet.deployPlans = [];
            deploy.trigger();
            tryVerify(() => fakeFleet.deployPlans.length > 0);
            const asked = fakeFleet.deployPlans.slice();
            const left = page.selected.slice();
            fakeFleet.nodes = nodes;

            verify(asked.every(names => names.length === 1 && names[0] === "alpha"), JSON.stringify(asked));
            compare(left, data.keep ? ["alpha"] : [], "a node that is gone stays selected");
        }

        function test_aRunningDeployLocksTheRowsAndTheAction(): void {
            const page = createTemporaryObject(pageComponent, root);
            waitForRendering(page);

            fakeFleet.deploying = true;
            verify(!action(page, "fleetDeploy").enabled);
            compare(action(page, "fleetDeploy").text, "Deploying…");
            verify(!findChild(findChild(page, "fleetRow_alpha"), "nodeSelect").enabled);
            verify(findChild(page, "fleetDeployResult").visible);
            fakeFleet.deploying = false;
            verify(!findChild(page, "fleetDeployResult").visible);
        }

        function test_theRowsRollBackOpensTheSheetWithItsRecord(): void {
            const page = createTemporaryObject(pageComponent, root);
            waitForRendering(page);
            fakeFleet.rollbackCalls = [];

            findChild(findChild(page, "fleetRow_alpha"), "nodeRollback").clicked();
            tryCompare(page.rollbackSheet, "opened", true);
            compare(page.rollbackSheet.node, "alpha");
            page.rollbackSheet.customFooterActions.find(each => each.objectName === "rollbackConfirm").trigger();
            compare(fakeFleet.rollbackCalls, ["alpha /nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-test"]);
        }

        function test_aRunningRollBackLocksTheDeploy(): void {
            const page = createTemporaryObject(pageComponent, root);
            waitForRendering(page);

            fakeFleet.rollback = {
                node: "alpha",
                running: true,
                result: "",
                detail: ""
            };
            verify(!action(page, "fleetDeploy").enabled);
            verify(!findChild(findChild(page, "fleetRow_alpha"), "nodeRollback").enabled);
            verify(findChild(page, "fleetRollbackResult").visible);
            fakeFleet.rollback = {
                node: "",
                running: false,
                result: "",
                detail: ""
            };
            verify(action(page, "fleetDeploy").enabled);
        }

        function test_readingTheHiveShowsALoadingState(): void {
            const nodes = fakeFleet.nodes;
            const page = createTemporaryObject(pageComponent, root);
            waitForRendering(page);

            fakeFleet.loading = true;
            verify(findChild(page, "fleetReading").visible);
            verify(!findChild(page, "fleetLoading").visible);

            fakeFleet.nodes = [];
            const message = findChild(page, "fleetLoading");
            tryVerify(() => message.visible);
            verify(!findChild(page, "fleetPlaceholder").visible);
            verify(waitForRendering(page));
            const middle = message.mapToItem(page, 0, message.height / 2).y;
            verify(Math.abs(middle - page.height / 2) < page.height / 10, `${middle} of ${page.height}`);

            // Whether the flake has a hive is not known yet.
            fakeFleet.available = false;
            verify(message.visible && !findChild(page, "fleetPlaceholder").visible);
            fakeFleet.available = true;

            fakeFleet.loading = false;
            fakeFleet.nodes = nodes;
        }

        // The model keeps the rows over a reload of the same flake, as after a save or an install.
        function test_aReloadKeepsTheRowsAndNeverSaysNoHive(): void {
            const page = createTemporaryObject(pageComponent, root);
            waitForRendering(page);

            fakeFleet.loading = true;
            verify(findChild(page, "fleetRow_alpha") !== null);
            verify(findChild(page, "fleetTable").visible);
            verify(!findChild(page, "fleetPlaceholder").visible);
            verify(!action(page, "fleetDeploy").enabled);
            verify(!action(page, "fleetCheckAll").enabled);

            fakeFleet.loading = false;
            verify(findChild(page, "fleetTable").visible);
        }

        name: "FleetPage"
        when: windowShown
    }
}
