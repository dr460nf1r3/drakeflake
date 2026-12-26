pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../main/helpers.js" as Helpers

// As wide as the longest size, so the numbers of a list stand below each other.
RowLayout {
    id: columns

    property real size: 0
    required property real freed
    // Nothing can free the system itself.
    required property bool system
    // There is room for the size without the dependencies.
    property bool wide: false

    spacing: Kirigami.Units.largeSpacing

    TextMetrics {
        id: itselfRoom

        font: Kirigami.Theme.smallFont
        text: qsTr("%1 itself").arg(Helpers.size(1023 * 1024 * 1024))
    }

    TextMetrics {
        id: freedRoom

        font: Kirigami.Theme.defaultFont
        text: qsTr("frees %1").arg(Helpers.size(1023 * 1024 * 1024))
    }

    Controls.Label {
        objectName: "itselfSize"
        Layout.preferredWidth: Math.ceil(itselfRoom.width)
        Layout.alignment: Qt.AlignBaseline
        visible: columns.wide
        horizontalAlignment: Text.AlignRight
        text: qsTr("%1 itself").arg(Helpers.size(columns.size))
        font: Kirigami.Theme.smallFont
        opacity: 0.75
    }

    Controls.Label {
        objectName: "freedSize"
        Layout.preferredWidth: Math.ceil(freedRoom.width)
        Layout.alignment: Qt.AlignBaseline
        horizontalAlignment: Text.AlignRight
        text: columns.system ? "" : qsTr("frees %1").arg(Helpers.size(columns.freed))
    }
}
