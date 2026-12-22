pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../../components"
import "status.js" as Status

// While a check reads the node, its last reach stays next to the indicator.
Row {
    id: cell

    required property var modelData
    readonly property bool beingChecked: cell.modelData.checking === true
    readonly property bool checked: cell.modelData.reach !== undefined && cell.modelData.reach !== "unchecked"

    spacing: Kirigami.Units.smallSpacing
    clip: true

    Controls.BusyIndicator {
        objectName: "nodeCheckingBusy"
        anchors.verticalCenter: parent.verticalCenter
        visible: cell.beingChecked
        running: cell.beingChecked
        implicitWidth: Kirigami.Units.iconSizes.small
        implicitHeight: Kirigami.Units.iconSizes.small
        padding: 0
        Accessible.name: qsTr("Checking %1").arg(cell.modelData.name)
    }

    Tag {
        objectName: "nodeChecking"
        anchors.verticalCenter: parent.verticalCenter
        visible: cell.beingChecked
        text: qsTr("checking…")
        tone: "info"
    }

    Tag {
        objectName: "nodeUnchecked"
        anchors.verticalCenter: parent.verticalCenter
        visible: !cell.checked && !cell.beingChecked
        text: qsTr("not checked yet")
    }

    Tag {
        objectName: "nodeReach"
        anchors.verticalCenter: parent.verticalCenter
        visible: cell.checked
        text: Status.reachText(cell.modelData.reach)
        tone: cell.modelData.reach === "online" ? "positive" : "negative"
    }
}
