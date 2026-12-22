pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

Kirigami.Action {
    id: action

    required property var system

    text: qsTr("Refresh")
    icon.name: "view-refresh"
    enabled: !action.system.busy
    displayHint: Kirigami.DisplayHint.IconOnly
    tooltip: qsTr("Re-evaluate options and values")

    onTriggered: action.system.reload()
}
