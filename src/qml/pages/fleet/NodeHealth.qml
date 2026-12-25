pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "status.js" as Status

// Paths and units come from the node, so every label is plain text.
ColumnLayout {
    id: part

    required property var modelData
    readonly property var reasons: part.modelData.health_reasons || []
    readonly property bool earlierRecord: (part.modelData.rollback || {}).earlier === true
    readonly property bool unrecorded: part.modelData.unrecorded === true || part.earlierRecord

    spacing: Kirigami.Units.smallSpacing
    visible: part.reasons.length > 0 || part.unrecorded

    Repeater {
        model: part.reasons

        delegate: Controls.Label {
            required property var modelData
            required property int index

            objectName: "nodeHealthReason_" + index
            Layout.fillWidth: true
            textFormat: Text.PlainText
            text: Status.healthReason(modelData.reason, modelData.detail)
            color: Kirigami.Theme.negativeTextColor
            wrapMode: Text.WrapAnywhere
        }
    }

    Controls.Label {
        objectName: "nodeUnrecorded"
        Layout.fillWidth: true
        visible: part.unrecorded
        textFormat: Text.PlainText
        text: part.earlierRecord ? qsTr("The state of this node could not be read before the last deploy, so its roll back record is from an earlier one.") : qsTr("No roll back record: the state of this node could not be read before the deploy.")
        color: Kirigami.Theme.neutralTextColor
        wrapMode: Text.Wrap
    }
}
