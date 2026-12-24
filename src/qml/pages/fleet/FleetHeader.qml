pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds
import "status.js" as Status

ColumnLayout {
    id: header

    required property string problem
    required property string message
    required property string version
    required property string tag
    required property int nodeCount
    required property int shownCount
    property string statusMessage: ""
    property string compareMessage: ""
    property bool loading: false
    property bool deploying: false
    property string deployResult: ""
    // Nodes the health check after the last deploy found not healthy.
    property int unhealthyCount: 0
    property var rollback: ({})
    readonly property bool rollbackShown: header.rollback.running === true || (header.rollback.result || "").length > 0
    property var upkeep: ({})
    property var bootstrap: ({})
    readonly property bool bootstrapShown: header.bootstrap.running === true || (header.bootstrap.result || "").length > 0

    signal queryEdited(string query)
    signal tagCleared
    signal resultsDismissed

    function focusSearch(): void {
        search.forceActiveFocus();
    }

    function clearSearch(): void {
        search.clear();
    }

    spacing: Kirigami.Units.smallSpacing

    Kirigami.InlineMessage {
        objectName: "fleetProblem"
        Layout.fillWidth: true
        visible: header.problem.length > 0
        type: header.problem === Kinds.fleetMissing || header.problem === Kinds.fleetOutdated ? Kirigami.MessageType.Warning : Kirigami.MessageType.Error
        text: Helpers.richText(header.message)
    }

    Kirigami.InlineMessage {
        objectName: "fleetStatusProblem"
        Layout.fillWidth: true
        visible: header.statusMessage.length > 0
        type: Kirigami.MessageType.Warning
        text: Helpers.richText(header.statusMessage)
    }

    Kirigami.InlineMessage {
        objectName: "fleetCompareProblem"
        Layout.fillWidth: true
        visible: header.compareMessage.length > 0
        type: Kirigami.MessageType.Warning
        text: Helpers.richText(header.compareMessage)
    }

    Kirigami.InlineMessage {
        objectName: "fleetDeployResult"
        Layout.fillWidth: true
        visible: header.deploying || header.deployResult.length > 0
        type: {
            if (header.deploying)
                return Kirigami.MessageType.Information;
            if (header.deployResult === "succeeded" && header.unhealthyCount === 0)
                return Kirigami.MessageType.Positive;
            return header.deployResult === "failed" ? Kirigami.MessageType.Error : Kirigami.MessageType.Warning;
        }
        text: {
            if (header.deploying)
                return qsTr("Deploying. The Console shows the output of colmena.");
            if (header.deployResult === "succeeded" && header.unhealthyCount > 0)
                return header.unhealthyCount === 1 ? qsTr("The deploy finished, but 1 node is not healthy. Its row lists the reasons and offers a roll back where a record exists.") : qsTr("The deploy finished, but %1 nodes are not healthy. Their rows list the reasons and offer a roll back where a record exists.").arg(header.unhealthyCount);
            if (header.deployResult === "succeeded")
                return qsTr("The deploy finished on every node.");
            if (header.deployResult === "failed")
                return qsTr("The deploy failed. The rows show which nodes failed, and the Console shows the output of colmena.");
            return qsTr("The deploy was cancelled. A node that was activating can be left half switched.");
        }

        actions: Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly
            visible: !header.deploying

            onTriggered: header.resultsDismissed()
        }
    }

    Kirigami.InlineMessage {
        objectName: "fleetRollbackResult"
        Layout.fillWidth: true
        visible: header.rollbackShown
        type: {
            switch (header.rollback.result || "") {
            case "":
                return Kirigami.MessageType.Information;
            case "succeeded":
                return Kirigami.MessageType.Positive;
            case "cancelled":
                return Kirigami.MessageType.Warning;
            default:
                return Kirigami.MessageType.Error;
            }
        }
        text: {
            const said = Status.rollbackResult(header.rollback.result || "", header.rollback.node || "");
            const detail = header.rollback.detail || "";
            return Helpers.richText(detail.length > 0 ? qsTr("%1 %2").arg(said).arg(detail) : said);
        }

        actions: Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly
            visible: header.rollback.running !== true

            onTriggered: header.resultsDismissed()
        }
    }

    Kirigami.InlineMessage {
        objectName: "fleetUpkeepResult"
        Layout.fillWidth: true
        visible: (header.upkeep.chore || "").length > 0
        type: {
            if (header.upkeep.running === true)
                return Kirigami.MessageType.Information;
            switch (header.upkeep.result || "") {
            case "succeeded":
                return Kirigami.MessageType.Positive;
            case "cancelled":
                return Kirigami.MessageType.Warning;
            default:
                return Kirigami.MessageType.Error;
            }
        }
        text: Status.upkeepResult(header.upkeep)

        actions: Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly
            visible: header.upkeep.running !== true

            onTriggered: header.resultsDismissed()
        }
    }

    Kirigami.InlineMessage {
        objectName: "fleetBootstrapResult"
        Layout.fillWidth: true
        visible: header.bootstrapShown
        type: {
            if (header.bootstrap.running === true)
                return Kirigami.MessageType.Information;
            switch (header.bootstrap.result || "") {
            case "succeeded":
                return Kirigami.MessageType.Positive;
            case "cancelled":
                return Kirigami.MessageType.Warning;
            default:
                return Kirigami.MessageType.Error;
            }
        }
        text: Helpers.richText(Status.bootstrapResult(header.bootstrap))

        actions: Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly
            visible: header.bootstrap.running !== true

            onTriggered: header.resultsDismissed()
        }
    }

    RowLayout {
        Layout.fillWidth: true
        visible: header.nodeCount > 0
        spacing: Kirigami.Units.smallSpacing

        DebouncedSearchField {
            id: search

            objectName: "fleetSearch"
            Layout.fillWidth: true
            placeholderText: qsTr("Filter nodes by name or tag")

            onQueryEdited: query => header.queryEdited(query)
        }

        Tag {
            objectName: "fleetTag"
            visible: header.tag.length > 0
            text: header.tag
            tone: "info"
        }

        IconButton {
            objectName: "fleetTagClear"
            visible: header.tag.length > 0
            text: qsTr("Show nodes with any tag")
            icon.name: "edit-clear"

            onClicked: header.tagCleared()
        }
    }

    // With rows already shown, a read of the node list shows here. An empty page has its own placeholder.
    RowLayout {
        objectName: "fleetReading"
        visible: header.loading && header.nodeCount > 0
        spacing: Kirigami.Units.smallSpacing

        Controls.BusyIndicator {
            running: header.loading
            implicitWidth: Kirigami.Units.iconSizes.small
            implicitHeight: Kirigami.Units.iconSizes.small
            padding: 0
        }

        Controls.Label {
            text: qsTr("Reading the hive again. The rows below are from the last read.")
            opacity: 0.75
        }
    }

    Controls.Label {
        objectName: "fleetSummary"
        Layout.fillWidth: true
        visible: header.nodeCount > 0
        opacity: 0.75
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        text: {
            const nodes = header.shownCount === header.nodeCount ? (header.nodeCount === 1 ? qsTr("1 node") : qsTr("%1 nodes").arg(header.nodeCount)) : qsTr("%1 of %2 nodes").arg(header.shownCount).arg(header.nodeCount);
            return header.version.length > 0 ? qsTr("%1 · colmena %2").arg(nodes).arg(header.version) : nodes;
        }
    }
}
