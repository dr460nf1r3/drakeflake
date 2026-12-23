pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../../components"
import "columns.js" as Columns

// Roll back and bootstrap are rare. Leftmost, they never shift the common buttons.
Item {
    id: actions

    required property var modelData
    property real slot: Math.max(24, Kirigami.Units.iconSizes.sizeForLabels)
    property real spacing: Kirigami.Units.smallSpacing
    property var buttons: ({
            check: true,
            terminal: true,
            rollback: true,
            bootstrap: true
        })
    property bool checking: false
    // A kept row can name a node the flake no longer has.
    property bool loading: false
    property bool deploying: false
    property bool rollingBack: false
    property bool bootstrapping: false
    readonly property bool operating: actions.deploying || actions.rollingBack || actions.bootstrapping
    readonly property bool beingChecked: actions.modelData.checking === true
    readonly property var record: actions.modelData.rollback || null

    signal checkRequested
    signal terminalRequested
    signal rollbackRequested
    signal bootstrapRequested

    implicitWidth: Columns.actionsWidth(actions.buttons, actions.slot, actions.spacing)

    Row {
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        layoutDirection: Qt.RightToLeft
        spacing: actions.spacing

        Item {
            width: actions.slot
            height: actions.slot
            visible: actions.buttons.terminal === true

            IconButton {
                objectName: "nodeRowTerminal"
                anchors.fill: parent
                visible: Columns.canLogIn(actions.modelData)
                text: qsTr("Open a terminal on %1").arg(actions.modelData.name)
                icon.name: "dialog-scripts"

                onClicked: actions.terminalRequested()
            }
        }

        Item {
            width: actions.slot
            height: actions.slot
            visible: actions.buttons.check === true

            IconButton {
                objectName: "nodeCheck"
                anchors.fill: parent
                visible: actions.modelData.checkable === true && !actions.beingChecked
                enabled: !actions.checking && !actions.loading && !actions.operating
                text: qsTr("Check %1 again").arg(actions.modelData.name)
                icon.name: "view-refresh"

                onClicked: actions.checkRequested()
            }

            Controls.BusyIndicator {
                objectName: "nodeCheckBusy"
                // As small as the icons beside it. The style's own size fills the whole row.
                implicitWidth: Kirigami.Units.iconSizes.sizeForLabels
                implicitHeight: Kirigami.Units.iconSizes.sizeForLabels
                anchors.centerIn: parent
                padding: 0
                visible: actions.beingChecked
                running: actions.beingChecked
                Accessible.name: qsTr("Checking %1").arg(actions.modelData.name)
            }
        }

        Item {
            width: actions.slot
            height: actions.slot
            visible: actions.buttons.rollback === true

            IconButton {
                objectName: "nodeRollback"
                anchors.fill: parent
                visible: actions.record !== null
                enabled: !actions.operating && !actions.loading
                text: qsTr("Roll back %1…").arg(actions.modelData.name)
                icon.name: "edit-undo"

                onClicked: actions.rollbackRequested()
            }
        }

        Item {
            width: actions.slot
            height: actions.slot
            visible: actions.buttons.bootstrap === true

            IconButton {
                objectName: "nodeBootstrap"
                anchors.fill: parent
                visible: actions.modelData.bootstrappable === true
                enabled: !actions.operating && !actions.loading
                text: qsTr("Install NixOS on %1 with nixos-anywhere…").arg(actions.modelData.name)
                icon.name: "run-install"

                onClicked: actions.bootstrapRequested()
            }
        }
    }
}
