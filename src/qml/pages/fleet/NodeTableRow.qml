pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "columns.js" as Columns

// Every text here comes from the hive or the node, so each label is plain text.
Item {
    id: row

    required property var modelData
    // Column widths by column id, from NodeTable.
    property var widths: ({})
    // The columns that fit. A hidden cell keeps its value, and the details show it.
    property var shown: Columns.columns().map(column => column.id)
    property real actionSlot: Math.max(24, Kirigami.Units.iconSizes.sizeForLabels)
    property real actionSpacing: Kirigami.Units.smallSpacing
    // The action buttons that some row of the table shows.
    property var actionButtons: ({
            check: true,
            terminal: true,
            rollback: true,
            bootstrap: true
        })
    property real tableWidth: 0
    property real cellSpacing: Kirigami.Units.largeSpacing
    // A cell with nothing to show keeps its place, since a Row skips items of zero size.
    readonly property real cellHeight: Kirigami.Units.iconSizes.medium
    property bool expanded: false
    property bool checking: false
    property bool loading: false
    property bool deploying: false
    property bool rollingBack: false
    property bool bootstrapping: false
    property bool selected: false
    property var log: ({})
    property string refusal: ""
    readonly property var record: row.modelData.rollback || null

    signal toggleRequested(string name)
    signal tagChosen(string tag)
    signal rollbackRequested(string name, var record)
    signal checkRequested(string name)
    signal helpRequested(string anchor)
    signal selectToggled(string name, bool on)
    signal logRequested(string name, string unit)
    signal terminalRequested(string name)
    signal bootstrapRequested(string name)

    // A key that a control of the row leaves unhandled arrives here too.
    function toggleByKey(event: var): void {
        event.accepted = row.activeFocus;
        if (row.activeFocus)
            row.toggleRequested(row.modelData.name);
    }

    objectName: "fleetRow_" + row.modelData.name
    implicitWidth: row.tableWidth
    implicitHeight: line.height + (details.visible ? details.implicitHeight : 0)
    activeFocusOnTab: true
    Accessible.role: Accessible.Row
    Accessible.name: row.expanded ? qsTr("%1, details shown").arg(row.modelData.name) : qsTr("%1, details hidden").arg(row.modelData.name)

    Keys.onSpacePressed: event => row.toggleByKey(event)
    Keys.onReturnPressed: event => row.toggleByKey(event)
    Keys.onEnterPressed: event => row.toggleByKey(event)

    Rectangle {
        anchors.fill: line
        color: Kirigami.Theme.highlightColor
        opacity: row.activeFocus ? 0.15 : area.containsMouse ? 0.07 : 0
    }

    // Below the cells, so a control in a cell takes its own click.
    MouseArea {
        id: area

        objectName: "nodeRowArea"
        anchors.fill: line
        hoverEnabled: true

        onClicked: {
            row.forceActiveFocus();
            row.toggleRequested(row.modelData.name);
        }
    }

    Row {
        id: line

        width: row.tableWidth
        height: line.implicitHeight
        leftPadding: Kirigami.Units.largeSpacing
        topPadding: Kirigami.Units.smallSpacing
        bottomPadding: Kirigami.Units.smallSpacing
        spacing: row.cellSpacing

        // Disabled rather than hidden, so the names stay aligned and the row says it cannot be deployed.
        Controls.CheckBox {
            id: selectBox

            objectName: "nodeSelect"
            anchors.verticalCenter: parent.verticalCenter
            width: row.widths.select || implicitWidth
            enabled: (row.modelData.deployable === true || row.selected) && !row.deploying
            checked: row.selected
            Accessible.name: qsTr("Select %1 for a deploy").arg(row.modelData.name)
            Controls.ToolTip.text: row.modelData.deployable === true ? qsTr("Select for a deploy") : qsTr("This node cannot be deployed from here")
            Controls.ToolTip.visible: selectBox.hovered || selectBox.visualFocus
            Controls.ToolTip.delay: Kirigami.Units.toolTipDelay

            onToggled: {
                row.selectToggled(row.modelData.name, selectBox.checked);

                // The page owns the selection, so the box follows it again after a click.
                selectBox.checked = Qt.binding(() => row.selected);
            }
        }

        RowLayout {
            id: nodeCell

            anchors.verticalCenter: parent.verticalCenter
            width: row.widths.node || implicitWidth
            spacing: Kirigami.Units.smallSpacing

            Kirigami.Icon {
                objectName: "nodeExpander"
                implicitWidth: Kirigami.Units.iconSizes.small
                implicitHeight: Kirigami.Units.iconSizes.small
                source: row.expanded ? "go-down" : "go-next"
                Accessible.ignored: true
            }

            Controls.Label {
                id: nameLabel

                objectName: "nodeName"
                Layout.fillWidth: true
                Layout.minimumWidth: Kirigami.Units.gridUnit * 2
                textFormat: Text.PlainText
                elide: Text.ElideRight
                text: row.modelData.name
                font.bold: true
            }

            Tag {
                objectName: "thisMachine"
                visible: row.modelData.this_machine === true
                text: qsTr("this machine")
                tone: "info"
            }
        }

        NodeCell {
            objectName: "nodeTarget"
            anchors.verticalCenter: parent.verticalCenter
            visible: row.shown.includes("target")
            width: row.widths.target || 0
            value: Columns.cell("target", row.modelData)
        }

        Item {
            anchors.verticalCenter: parent.verticalCenter
            width: row.widths.tags || 0
            height: row.cellHeight
            visible: row.shown.includes("tags")
            clip: true

            Row {
                anchors.verticalCenter: parent.verticalCenter
                spacing: Kirigami.Units.smallSpacing

                Repeater {
                    model: row.modelData.tags || []

                    delegate: TagButton {
                        id: tagButton

                        required property string modelData

                        objectName: "nodeTag_" + tagButton.modelData
                        text: tagButton.modelData

                        onClicked: row.tagChosen(tagButton.modelData)
                    }
                }
            }
        }

        NodeOnlineCell {
            anchors.verticalCenter: parent.verticalCenter
            width: row.widths.online || 0
            height: row.cellHeight
            modelData: row.modelData
        }

        NodeStateCell {
            anchors.verticalCenter: parent.verticalCenter
            visible: row.shown.includes("state")
            width: row.widths.state || 0
            height: row.cellHeight
            modelData: row.modelData
        }

        Repeater {
            model: ["failed", "sync", "test_live", "reboot", "commit", "kernel", "deployed", "uptime", "nixpkgs", "disk", "checked"]

            delegate: NodeCell {
                required property string modelData

                objectName: Columns.cellName(modelData)
                anchors.verticalCenter: parent ? parent.verticalCenter : undefined
                width: row.widths[modelData] || 0
                visible: row.shown.includes(modelData)
                value: Columns.cell(modelData, row.modelData)
            }
        }

        NodeActions {
            anchors.verticalCenter: parent.verticalCenter
            width: row.widths.actions || implicitWidth
            height: row.cellHeight
            slot: row.actionSlot
            spacing: row.actionSpacing
            buttons: row.actionButtons
            modelData: row.modelData
            checking: row.checking
            loading: row.loading
            deploying: row.deploying
            rollingBack: row.rollingBack
            bootstrapping: row.bootstrapping

            onCheckRequested: row.checkRequested(row.modelData.name)
            onTerminalRequested: row.terminalRequested(row.modelData.name)
            onRollbackRequested: row.rollbackRequested(row.modelData.name, row.record)
            onBootstrapRequested: row.bootstrapRequested(row.modelData.name)
        }
    }

    NodeDetails {
        id: details

        objectName: "nodeDetails"
        y: line.height
        width: row.tableWidth
        indent: nodeCell.x + nameLabel.x
        visible: row.expanded
        modelData: row.modelData
        log: row.log
        refusal: row.refusal
        shown: row.shown

        onHelpRequested: anchor => row.helpRequested(anchor)
        onTagChosen: tag => row.tagChosen(tag)
        onLogRequested: unit => row.logRequested(row.modelData.name, unit)
    }

    Kirigami.Separator {
        anchors {
            left: parent.left
            right: parent.right
            bottom: parent.bottom
        }
    }
}
