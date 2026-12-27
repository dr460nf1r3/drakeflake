pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../../main/helpers.js" as Helpers

Kirigami.Action {
    id: action

    required property var app
    readonly property var impact: action.app.changeModel.impact
    readonly property bool hasChanges: action.app.changeModel.count > 0 || action.app.systemModel.unapplied.length > 0
    readonly property Component impactPage: Component {
        ImpactPage {
            app: action.app
        }
    }

    objectName: "checkImpact"
    text: action.impact.saves_first ? qsTr("Save and Check Impact") : qsTr("Check Impact")
    icon.name: "vcs-diff"
    visible: action.impact.available
    enabled: action.impact.state === "running" || (action.hasChanges && Helpers.canApply(action.app))
    tooltip: action.impact.saves_first ? qsTr("Write the generated file, build the system and compare it with the running one") : qsTr("Build the system with the staged changes and compare it with the running one")

    onTriggered: Helpers.push(action.app.pageStack, action.app.createPage(action.impactPage, {}))
}
