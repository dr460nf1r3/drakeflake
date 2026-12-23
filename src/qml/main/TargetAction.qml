pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

Kirigami.Action {
    id: targetAction

    required property var app
    readonly property var targets: targetAction.app.targetsModel

    objectName: "targetAction"
    text: qsTr("Target: %1").arg(targetAction.targets.active)
    icon.name: "folder-open"
    displayHint: Kirigami.DisplayHint.KeepVisible
    visible: targetAction.targets.targets.length > 1

    displayComponent: TargetButton {
        targets: targetAction.targets

        onChosen: name => targetAction.app.targetGuard.request(name)
        onManageRequested: targetAction.app.showSection("settings")
    }

    onTriggered: targetAction.app.globalDrawer.openTargets()
}
