import QtQuick
import QtTest

import "../src/qml/pages/fleet"
import "../src/qml/pages/fleet/columns.js" as Columns
import "../src/qml/pages/fleet/filter.js" as Filter

Item {
    id: root

    width: 1700
    height: 600

    Component {
        id: rowComponent

        NodeTableRow {
            tableWidth: 1650
            widths: ({
                    select: 30,
                    node: 160,
                    target: 150,
                    tags: 120,
                    online: 100,
                    state: 170,
                    failed: 60,
                    sync: 90,
                    test_live: 60,
                    reboot: 60,
                    commit: 80,
                    kernel: 70,
                    deployed: 100,
                    uptime: 80,
                    nixpkgs: 80,
                    disk: 120,
                    checked: 100,
                    actions: 80
                })
        }
    }

    SignalSpy {
        id: spy
    }

    TestCase {
        function node(overrides: var): var {
            return Object.assign({
                name: "alpha",
                target: "root@192.0.2.11",
                tags: ["web", "edge"],
                system: "x86_64-linux",
                this_machine: false,
                build_on_target: false,
                allow_local_deployment: false,
                keys: ["web.env"],
                disks: ["/dev/vda"]
            }, overrides || {});
        }

        function online(overrides: var): var {
            return node(Object.assign({
                checkable: true,
                reach: "online",
                detail: "",
                escalation: false,
                checked_at: 1797000000,
                state: "degraded",
                failed_units: ["<b>a</b>.service", "b.service"],
                reboot: "needed",
                test_live: "yes",
                kernel: "6.12.8",
                uptime: 90000,
                deployed: -1,
                commit: "not_recorded",
                revision: "",
                nixpkgs: "matches",
                nixpkgs_revision: "0123456789abcdef",
                root_free: 2 * 1073741824,
                nix_free: -1
            }, overrides || {}));
        }

        function rowWith(data: var, expanded: bool): var {
            const row = createTemporaryObject(rowComponent, root, {
                modelData: data,
                expanded: expanded === true
            });
            verify(!!row, "NodeTableRow exists");
            return row;
        }

        function listen(row: var, signalName: string): void {
            spy.clear();
            spy.target = row;
            spy.signalName = signalName;
        }

        function test_showsNameTargetAndFacts(): void {
            const row = rowWith(node(), true);

            compare(findChild(row, "nodeName").text, "alpha");
            compare(findChild(row, "nodeTarget").text, "root@192.0.2.11");
            compare(findChild(row, "nodeValue_system").text, "System: x86_64-linux");
            compare(findChild(row, "nodeValue_keys").text, "Keys: web.env");
            compare(findChild(row, "nodeValue_disks").text, "Disks: /dev/vda");
            verify(!findChild(row, "thisMachine").visible);
        }

        function test_nodeWithoutHostIsLocalOnly(): void {
            const row = rowWith(node({
                name: "gamma",
                target: "",
                keys: [],
                disks: [],
                build_on_target: true,
                this_machine: true
            }), true);

            compare(findChild(row, "nodeTarget").text, "local only");
            compare(findChild(row, "nodeValue_system").text, "System: x86_64-linux · builds on the node");
            verify(findChild(row, "thisMachine").visible);
            verify(!findChild(row, "nodeValue_keys").visible);
        }

        function test_brokenNodeKeepsItsLineWithTheError(): void {
            const row = rowWith(node({
                name: "delta",
                broken: true,
                error: "<b>delta</b> has no address yet"
            }), true);

            const state = findChild(row, "nodeBroken");
            verify(state.visible);
            compare(state.text, "does not evaluate");
            compare(findChild(row, "nodeSync").text, "");
            verify(!findChild(row, "nodeSyncError").visible);
            verify(findChild(row, "nodeError").visible);
            compare(findChild(row, "nodeError").text, "<b>delta</b> has no address yet");
            compare(findChild(row, "nodeError").textFormat, Text.PlainText);
        }

        function test_brokenNodeWithoutMessageSaysSo(): void {
            const row = rowWith(node({
                broken: true,
                error: ""
            }), true);

            compare(findChild(row, "nodeBroken").text, "does not evaluate");
            compare(findChild(row, "nodeError").text, "colmena cannot evaluate the deployment options of this node.");
        }

        function test_hiveTextStaysPlain(): void {
            const row = rowWith(node({
                name: "<b>x</b> <nixpkgs>",
                target: "<i>root</i>@192.0.2.11",
                tags: ["<u>t</u>"]
            }), true);

            const name = findChild(row, "nodeName");
            compare(name.textFormat, Text.PlainText);
            compare(name.text, "<b>x</b> <nixpkgs>");
            verify(!!findChild(row, "nodeTag_<u>t</u>"));
        }

        function test_tagButtonChoosesTheTagAndKeepsTheRowClosed(): void {
            const row = rowWith(node());
            listen(row, "tagChosen");
            const toggles = createTemporaryObject(spyComponent, root, {
                target: row,
                signalName: "toggleRequested"
            });

            mouseClick(findChild(row, "nodeTag_edge"));

            compare(spy.count, 1);
            compare(spy.signalArguments[0][0], "edge");
            compare(toggles.count, 0);
        }

        function test_onlineNodeShowsItsStatusInTheCells(): void {
            const row = rowWith(online(), true);

            compare(findChild(row, "nodeReach").text, "online");
            compare(findChild(row, "nodeState").text, "degraded");
            compare(findChild(row, "nodeState").tone, "negative");
            compare(findChild(row, "nodeTestLive").text, "live");
            compare(findChild(row, "nodeReboot").text, "needed");
            compare(findChild(row, "nodeFailedCount").text, "2");
            compare(findChild(row, "nodeKernel").text, "6.12.8");
            compare(findChild(row, "nodeUptime").text, "up 1 day");
            compare(findChild(row, "nodeCommit").text, "not recorded");
            compare(findChild(row, "nodeNixpkgs").text, "matches");
            compare(findChild(row, "nodeDeployed").text, "");
            verify(findChild(row, "nodeFailedUnits").visible);
            const unit = findChild(row, "nodeFailedUnit_<b>a</b>.service");
            compare(unit.text, "<b>a</b>.service");
            compare(unit.textFormat, Text.PlainText);
            const log = findChild(row, "nodeShowLog_<b>a</b>.service");
            compare(log.parent, unit.parent, "the button is not on the line of its unit");
            compare(findChild(row, "nodeValue_uptime").text, "Uptime: up 1 day");
            verify(findChild(row, "nodeValue_disk").text.startsWith("Disk: / "), findChild(row, "nodeValue_disk").text);
            compare(findChild(row, "nodeValue_commit").text, "Commit: not recorded");
            compare(findChild(row, "nodeValue_nixpkgs").text, "nixpkgs: matches the lock");
            verify(findChild(row, "nodeChecked").text.length > 0);
            verify(!findChild(row, "nodeDetail").visible);
        }

        // The labelled values share lines on a wide row.
        function test_theValuesFlowIntoColumns(): void {
            const row = rowWith(online(), true);
            row.shown = ["online", "state"];
            const values = findChild(row, "nodeValues");
            waitForRendering(row);

            verify(values.columns > 1, "columns " + values.columns);
            compare(findChild(row, "nodeValue_system").y, findChild(row, "nodeValue_keys").y);
            verify(values.height < 16 * findChild(row, "nodeValue_kernel").height, "height " + values.height);
        }

        function test_theDetailsListEveryValueInAWideTable(): void {
            const row = rowWith(online(), true);
            compare(row.shown.length, Columns.columns().length);

            for (const name of ["target", "state", "failed", "test_live", "reboot", "commit", "kernel", "uptime", "nixpkgs", "disk", "tags"])
                verify(findChild(row, "nodeValue_" + name).visible, name + " is missing");
        }

        function test_aValueThatIsNotKnownHasNoLine(): void {
            const row = rowWith(online({
                in_sync: "unknown",
                tags: []
            }), true);
            const listed = name => findChild(row, "nodeValue_" + name).visible;

            verify(!listed("sync"));
            verify(!listed("tags"));
            row.modelData = online({
                in_sync: "yes"
            });
            verify(listed("sync"));
            row.modelData = online({
                reach: "offline"
            });
            verify(!listed("kernel"));
            verify(listed("target"));
            verify(!findChild(row, "nodeFailedUnits").visible);
        }

        // "no" is a tag, a value the node did not report is a dimmed dash.
        function test_unknownReadsDifferentlyFromNo(): void {
            const row = rowWith(online({
                state: "running",
                failed_units: [],
                reboot: "no",
                test_live: "unknown"
            }));

            compare(findChild(row, "nodeState").tone, "positive");
            compare(findChild(row, "nodeReboot").text, "no");
            verify(findChild(row, "nodeReboot").tagged);
            compare(findChild(row, "nodeTestLive").text, "");
            verify(!findChild(row, "nodeTestLive").tagged);
            compare(findChild(row, "nodeTestLive").Accessible.name, "unknown");
            compare(findChild(row, "nodeFailedCount").text, "0");
        }

        function test_offlineNodeShowsTheReason(): void {
            const row = rowWith(online({
                reach: "offline",
                detail: "ssh: connect to host 192.0.2.12 port 22: Connection timed out"
            }), true);

            compare(findChild(row, "nodeReach").text, "offline");
            compare(findChild(row, "nodeReach").tone, "negative");
            verify(!findChild(row, "nodeState").visible);
            compare(findChild(row, "nodeReboot").text, "");
            compare(findChild(row, "nodeValue_kernel").text, "Kernel: —");
            verify(findChild(row, "nodeDetail").visible);
            compare(findChild(row, "nodeDetail").textFormat, Text.PlainText);
            compare(findChild(row, "nodeDetail").text, "ssh: connect to host 192.0.2.12 port 22: Connection timed out");
        }

        function test_refusedEscalationExplainsSudo(): void {
            const row = rowWith(online({
                reach: "failed",
                escalation: true
            }), true);

            verify(findChild(row, "nodeEscalation").visible);
            listen(row, "helpRequested");
            findChild(row, "nodeEscalationHelp").clicked();
            compare(spy.count, 1);
            compare(spy.signalArguments[0][0], "nodes-with-another-user");
        }

        function test_checkButtonAsksForThisNode(): void {
            const row = rowWith(node({
                checkable: true,
                reach: "unchecked"
            }));
            verify(findChild(row, "nodeUnchecked").visible);
            listen(row, "checkRequested");

            findChild(row, "nodeCheck").clicked();
            compare(spy.count, 1);
            compare(spy.signalArguments[0][0], "alpha");

            row.checking = true;
            verify(!findChild(row, "nodeCheck").enabled);
            verify(!findChild(rowWith(node({
                target: "",
                checkable: false
            })), "nodeCheck").visible);
        }

        function test_syncCellFollowsTheComparison(): void {
            compare(findChild(rowWith(node()), "nodeSync").text, "");
            compare(findChild(rowWith(node({
                in_sync: "no"
            })), "nodeSync").text, "out of sync");

            const row = rowWith(node({
                in_sync: "not_evaluated",
                expected_error: "<b>delta</b> has no system yet"
            }), true);
            compare(findChild(row, "nodeSync").text, "does not evaluate");
            compare(findChild(row, "nodeSyncError").text, "<b>delta</b> has no system yet");
            compare(findChild(row, "nodeSyncError").textFormat, Text.PlainText);
        }

        function test_deployProgressAndItsErrorShow(): void {
            const idle = rowWith(node(), true);
            verify(!findChild(idle, "nodeDeploy").visible);
            verify(!findChild(idle, "nodeDeployError").visible);

            const failed = rowWith(node({
                deploy: "failed",
                deploy_error: "<b>Child</b> process exited with error code: 255"
            }), true);
            compare(findChild(failed, "nodeDeploy").text, "deploy failed");
            compare(findChild(failed, "nodeDeployError").textFormat, Text.PlainText);
            compare(findChild(failed, "nodeDeployError").text, "<b>Child</b> process exited with error code: 255");
            verify(!findChild(failed, "nodeDeploySkipped").visible);

            const later = rowWith(node({
                deploy: "not_started",
                deploy_skipped: "earlier_run_failed"
            }), true);
            compare(findChild(later, "nodeDeploy").text, "not started");
            verify(findChild(later, "nodeDeploySkipped").text.startsWith("An earlier colmena run"));
        }

        function test_onlyADeployableNodeCanBeSelected(): void {
            const row = rowWith(node({
                deployable: true
            }));
            const box = findChild(row, "nodeSelect");
            listen(row, "selectToggled");

            verify(box.enabled);
            box.toggle();
            box.toggled();
            compare(spy.count, 1);
            compare(spy.signalArguments[0][1], true);
            verify(!box.checked);
            row.selected = true;
            verify(box.checked);

            row.deploying = true;
            verify(!box.enabled);
        }

        // Without this a node that stopped evaluating could never leave the selection.
        function test_aSelectedNodeThatCannotBeDeployedCanBeUnchecked(): void {
            const row = rowWith(node({
                deployable: false
            }));
            const box = findChild(row, "nodeSelect");

            verify(!box.enabled);
            row.selected = true;
            verify(box.enabled);
            verify(box.checked);
        }

        function test_filterMatchesNameOrTag(): void {
            const nodes = [node(), node({
                    name: "beta",
                    tags: ["db"]
                })];
            const names = shown => shown.map(each => each.name);

            compare(names(Filter.visible(nodes, "", "")), ["alpha", "beta"]);
            compare(names(Filter.visible(nodes, "BET", "")), ["beta"]);
            compare(names(Filter.visible(nodes, "ed", "")), ["alpha"]);
            compare(names(Filter.visible(nodes, "", "db")), ["beta"]);
            compare(names(Filter.visible(nodes, "alpha", "db")), []);
        }

        name: "NodeTableRow"
        when: windowShown
    }

    Component {
        id: spyComponent

        SignalSpy {
        }
    }
}
