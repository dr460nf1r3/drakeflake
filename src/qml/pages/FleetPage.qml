pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "fleet"
import "fleet/columns.js" as Columns
import "fleet/filter.js" as Filter

Kirigami.Page {
    id: page

    required property var app
    readonly property var fleet: page.app.fleetModel
    readonly property var nodes: page.fleet.nodes
    property string query: ""
    property string tag: ""
    readonly property var shown: Columns.sorted(Filter.visible(page.nodes, page.query, page.tag), page.sortColumn, page.sortDescending)
    // Kept on the page, so a refresh of the rows keeps the order and the open details.
    property string sortColumn: "node"
    property bool sortDescending: false
    property var expanded: ({})
    readonly property bool allExpanded: page.shown.length > 0 && page.shown.every(node => page.expanded[node.name] === true)
    // A refusal to start, such as a remote flake, which the model's status message never carries.
    property string checkError: ""
    property string compareError: ""
    // Why the last log or terminal of a node did not start, by node name.
    property var remoteRefusal: ({})
    readonly property bool checking: page.fleet.checking === true
    readonly property bool comparing: page.fleet.comparing === true
    readonly property bool deploying: page.fleet.deploying === true
    readonly property var rollback: page.fleet.rollback || ({})
    readonly property bool rollingBack: page.rollback.running === true
    readonly property var bootstrap: page.fleet.bootstrap || ({})
    readonly property bool bootstrapping: page.bootstrap.running === true
    readonly property var upkeep: page.fleet.upkeep || ({})
    readonly property bool maintaining: page.upkeep.running === true
    readonly property bool operating: page.deploying || page.maintaining || page.rollingBack || page.bootstrapping
    readonly property alias deploySheet: deploySheet
    readonly property alias rollbackSheet: rollbackSheet
    readonly property alias bootstrapSheet: bootstrapSheet
    readonly property alias upkeepSheet: upkeepSheet
    // Empty while another flake loads.
    readonly property string flake: (page.fleet.settings || {}).flake || ""
    property string lastFlake: ""
    // Names of the checked rows that can still be deployed.
    property var selected: []
    readonly property var deployNames: page.selected.filter(name => page.nodes.some(node => node.name === name && node.deployable === true))
    readonly property var pendingNames: page.nodes.filter(node => node.in_sync === "no" && node.deployable === true).map(node => node.name)

    function focusSearch(): void {
        fleetHeader.focusSearch();
    }

    // The checked nodes, or without any the ones `fallback` picks.
    function maintain(chore: string, fallback: var): void {
        const picked = node => page.selected.length > 0 ? page.selected.includes(node.name) : fallback(node);
        page.upkeepSheet.show(chore, page.nodes.filter(node => node.deployable === true && picked(node)));
    }

    function toggle(name: string, on: bool): void {
        const others = page.selected.filter(other => other !== name);
        page.selected = on ? others.concat([name]) : others;
    }

    function startOver(): void {
        page.selected = [];
        page.expanded = {};
        page.query = "";
        page.tag = "";
        page.checkError = "";
        page.compareError = "";
        page.remoteRefusal = {};
        fleetHeader.clearSearch();
    }

    function sortBy(column: string): void {
        page.sortDescending = page.sortColumn === column ? !page.sortDescending : false;
        page.sortColumn = column;
    }

    function toggleDetails(name: string): void {
        const next = Object.assign({}, page.expanded);
        next[name] = next[name] !== true;
        page.expanded = next;
    }

    // The table only creates the rows in view, so a row far down exists after this.
    function showRow(name: string): void {
        const index = page.shown.findIndex(node => node.name === name);
        if (index >= 0)
            list.positionViewAtIndex(index, ListView.Beginning);
    }

    function setAllDetails(open: bool): void {
        const next = {};
        if (open) {
            for (const node of page.shown)
                next[node.name] = true;
        }
        page.expanded = next;
    }

    title: qsTr("Fleet")
    padding: 0
    Kirigami.Theme.inherit: false
    Kirigami.Theme.colorSet: Kirigami.Theme.View

    actions: [
        Kirigami.Action {
            objectName: "fleetDeploy"
            text: {
                if (page.deploying)
                    return qsTr("Deploying…");
                return page.selected.length > 0 ? qsTr("Deploy %1…").arg(page.deployNames.length) : qsTr("Deploy…");
            }
            icon.name: "system-run"
            enabled: page.fleet.available && !page.fleet.loading && !page.operating && page.nodes.some(node => node.deployable === true)
            tooltip: page.selected.length > 0 ? qsTr("Deploy the checked nodes with colmena") : qsTr("Deploy every node with a target host with colmena, except those that were offline")

            onTriggered: {
                // An empty list means every node, so the sheet gets the whole selection and names what it leaves out.
                deploySheet.show(page.selected);
                page.selected = page.selected.filter(name => page.nodes.some(node => node.name === name));
            }
        },
        Kirigami.Action {
            objectName: "fleetMaintenance"
            text: page.maintaining ? qsTr("Maintenance Runs…") : qsTr("Maintenance")
            icon.name: "configure"
            enabled: page.fleet.available && !page.fleet.loading && !page.operating && page.nodes.some(node => node.deployable === true)

            Kirigami.Action {
                objectName: "fleetCollect"
                text: qsTr("Collect Garbage…")
                icon.name: "edit-delete"

                onTriggered: page.maintain("collect", () => true)
            }

            Kirigami.Action {
                objectName: "fleetRestart"
                text: qsTr("Restart Nodes…")
                icon.name: "system-reboot"

                onTriggered: page.maintain("restart", node => node.reboot === "needed")
            }

            Kirigami.Action {
                objectName: "fleetNextBoot"
                text: qsTr("Deploy for Next Boot…")
                icon.name: "system-run"

                onTriggered: deploySheet.showForNextBoot(page.selected)
            }
        },
        Kirigami.Action {
            objectName: "fleetCompare"
            text: page.comparing ? qsTr("Comparing…") : qsTr("Compare with Flake")
            icon.name: "vcs-diff"
            enabled: page.fleet.available && !page.fleet.loading && !page.comparing && page.nodes.length > 0
            tooltip: qsTr("Evaluate the system of every node and compare it with the system the node runs. A hive that imports from derivations builds them first.")

            onTriggered: page.compareError = page.fleet.compare()
        },
        Kirigami.Action {
            objectName: "fleetCompareCancel"
            text: qsTr("Cancel Comparison")
            icon.name: "process-stop"
            visible: page.comparing

            onTriggered: page.fleet.cancel_compare()
        },
        Kirigami.Action {
            objectName: "fleetSelectPending"
            text: qsTr("Select Out of Sync")
            icon.name: "dialog-ok-apply"
            visible: page.pendingNames.length > 0
            tooltip: qsTr("Check the box of every node that runs another system than the flake builds")

            onTriggered: page.selected = page.pendingNames
        },
        Kirigami.Action {
            objectName: "fleetCheckAll"
            text: page.fleet.checking ? qsTr("Checking…") : qsTr("Check All Nodes")
            icon.name: "network-connect"
            enabled: page.fleet.available && !page.fleet.loading && !page.fleet.checking && !page.operating && page.nodes.some(node => node.checkable)
            tooltip: qsTr("Read the status of every node with a target host over SSH")

            onTriggered: page.checkError = page.fleet.check_all()
        },
        Kirigami.Action {
            objectName: "fleetReload"
            text: qsTr("Refresh")
            icon.name: "view-refresh"
            displayHint: Kirigami.DisplayHint.IconOnly
            enabled: page.fleet.available && !page.fleet.loading
            tooltip: qsTr("Evaluate the node list of the hive again with colmena")

            onTriggered: page.fleet.reload()
        },
        Kirigami.Action {
            objectName: "fleetExpandAll"
            text: page.allExpanded ? qsTr("Collapse All") : qsTr("Expand All")
            icon.name: page.allExpanded ? "collapse-all" : "expand-all"
            enabled: page.shown.length > 0
            tooltip: page.allExpanded ? qsTr("Hide the details of every row") : qsTr("Show the details of every row")

            onTriggered: page.setAllDetails(!page.allExpanded)
        }
    ]

    // An older refusal would hide what the new run finds.
    onCheckingChanged: {
        if (page.checking)
            page.checkError = "";
    }
    onComparingChanged: {
        if (page.comparing)
            page.compareError = "";
    }
    onFlakeChanged: {
        if (page.flake.length === 0)
            return;
        if (page.lastFlake.length > 0 && page.lastFlake !== page.flake)
            page.startOver();
        page.lastFlake = page.flake;
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        FleetHeader {
            id: fleetHeader

            Layout.fillWidth: true
            // A nested layout fills the free height by default.
            Layout.fillHeight: false
            Layout.margins: Kirigami.Units.largeSpacing
            problem: page.fleet.problem
            message: page.fleet.message
            version: page.fleet.version
            tag: page.tag
            nodeCount: page.nodes.length
            shownCount: page.shown.length
            statusMessage: page.checkError.length > 0 ? page.checkError : page.fleet.status_message || ""
            compareMessage: page.compareError.length > 0 ? page.compareError : page.fleet.compare_message || ""
            loading: page.fleet.loading === true
            deploying: page.deploying
            deployResult: page.fleet.deploy_result || ""
            unhealthyCount: page.nodes.filter(node => node.health === "unhealthy").length
            rollback: page.rollback
            upkeep: page.upkeep
            bootstrap: page.bootstrap

            onQueryEdited: query => page.query = query
            onTagCleared: page.tag = ""
            onResultsDismissed: page.fleet.dismiss_results()
        }

        NodeTable {
            id: list

            Layout.fillWidth: true
            Layout.fillHeight: true
            visible: list.count > 0
            rows: page.shown
            sortColumn: page.sortColumn
            sortDescending: page.sortDescending
            expanded: page.expanded
            selected: page.selected
            checking: page.checking
            loading: page.fleet.loading === true
            deploying: page.deploying || page.maintaining
            rollingBack: page.rollingBack
            bootstrapping: page.bootstrapping
            log: page.fleet.log || ({})
            refusal: page.remoteRefusal

            onSortRequested: column => page.sortBy(column)
            onToggleRequested: name => page.toggleDetails(name)
            onTagChosen: tag => page.tag = tag
            onSelectToggled: (name, on) => page.toggle(name, on)
            onCheckRequested: name => page.checkError = page.fleet.check_node(name)
            onHelpRequested: anchor => page.app.showDoc("fleet.md", anchor)
            onRollbackRequested: (name, record) => rollbackSheet.show(name, record)
            onBootstrapRequested: name => bootstrapSheet.show(name)
            onLogRequested: (name, unit) => page.remoteRefusal = {
                    node: name,
                    text: page.fleet.show_log(name, unit)
                }
            onTerminalRequested: name => {
                page.remoteRefusal = {
                    node: name,
                    text: page.fleet.open_terminal(name)
                };

                // The refusal shows in the details, so a click in the action cell opens them.
                if (page.remoteRefusal.text.length > 0 && page.expanded[name] !== true)
                    page.toggleDetails(name);
            }
        }

        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true
            visible: list.count === 0

            LoadingMessage {
                objectName: "fleetLoading"
                anchors.centerIn: parent
                width: parent.width - Kirigami.Units.gridUnit * 4
                visible: page.fleet.loading
                text: page.fleet.available ? qsTr("Reading the hive. colmena evaluates the deployment options of every node…") : qsTr("Loading the flake…")
            }

            Kirigami.PlaceholderMessage {
                objectName: "fleetPlaceholder"
                anchors.centerIn: parent
                width: parent.width - Kirigami.Units.gridUnit * 4
                visible: page.fleet.problem.length === 0 && !page.fleet.loading
                icon.name: "network-connect"
                text: {
                    if (!page.fleet.available)
                        return qsTr("No colmena hive");
                    return page.nodes.length > 0 ? qsTr("No node matches") : qsTr("No nodes");
                }
                explanation: {
                    if (!page.fleet.available)
                        return qsTr("The loaded flake has no colmenaHive output.");
                    return page.nodes.length > 0 ? qsTr("Clear the filter or the tag to see every node.") : qsTr("The colmenaHive output of this flake has no nodes.");
                }
            }
        }
    }

    DeploySheet {
        id: deploySheet

        fleet: page.fleet
    }

    RollbackSheet {
        id: rollbackSheet

        fleet: page.fleet
    }

    UpkeepSheet {
        id: upkeepSheet

        fleet: page.fleet
    }

    BootstrapSheet {
        id: bootstrapSheet

        fleet: page.fleet
        setupModel: page.app.setupModel

        onRememberRefused: why => page.app.showPassiveNotification(Helpers.richText(qsTr("The changed install options were not saved. %1").arg(why)), "long")
    }
}
