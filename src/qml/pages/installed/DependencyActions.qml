pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../../components"

Flow {
    id: actions

    required property var owner
    readonly property var uses: actions.owner.uses

    spacing: Kirigami.Units.smallSpacing

    LabelButton {
        objectName: "dependencyStart"
        visible: actions.owner.depth > 0
        text: qsTr("Start Here")
        icon.name: "go-next"

        onClicked: actions.owner.startRequested()
    }

    LabelButton {
        objectName: "dependencyFirst"
        visible: actions.owner.again
        text: qsTr("Go to the First")
        icon.name: "go-up"

        onClicked: actions.owner.firstRequested()
    }

    LabelButton {
        objectName: "dependencyWhichFile"
        visible: actions.owner.depth > 0
        enabled: actions.owner.evidence !== "asking"
        text: qsTr("Find the File")
        icon.name: "search"

        onClicked: actions.owner.evidenceRequested()
    }

    LabelButton {
        objectName: "dependencyOption"
        visible: actions.uses.option.length > 0
        text: qsTr("Show %1").arg(actions.uses.option)
        icon.name: "view-list-details"

        onClicked: actions.owner.optionRequested()
    }

    LabelButton {
        objectName: "dependencyRemove"
        visible: actions.owner.removable
        text: qsTr("Remove from My File…")
        icon.name: "list-remove"

        onClicked: actions.owner.removeRequested()
    }

    LabelButton {
        objectName: "dependencyDetails"
        visible: actions.owner.known
        text: qsTr("Package Details")
        icon.name: "package"

        onClicked: actions.owner.detailsRequested()
    }

    LabelButton {
        objectName: "dependencyLog"
        visible: actions.uses.has_log
        enabled: !actions.owner.busy
        text: qsTr("Build Log")
        icon.name: "text-x-log"

        onClicked: actions.owner.logRequested()
    }

    LabelButton {
        objectName: "dependencyCopy"
        text: qsTr("Copy Path")
        icon.name: "edit-copy"

        onClicked: actions.owner.copyRequested()
    }
}
