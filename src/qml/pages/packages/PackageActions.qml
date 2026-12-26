pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "lists.js" as Lists
import "places.js" as Places

Flow {
    id: actions

    required property var details
    readonly property bool wholeSystem: actions.details.app.systemModel.capabilities.whole_system

    spacing: Kirigami.Units.smallSpacing

    AddButton {
        details: actions.details
    }

    LabelButton {
        visible: actions.details.pkgState === "managed"
        text: Places.removeLabel(actions.details.specialisation, actions.wholeSystem)
        icon.name: "list-remove"

        onClicked: actions.details.stage(false)
    }

    MoveButtons {
        details: actions.details
    }

    LabelButton {
        objectName: "removeFromMyFile"
        visible: !Places.isSpecialisation(actions.details.specialisation) && Lists.canRemove(actions.details)
        text: qsTr("Remove from My File…")
        icon.name: "list-remove"

        onClicked: Lists.remove(actions.details.app, actions.details.attr)
    }

    LabelButton {
        objectName: "undoPackage"
        visible: actions.details.pkgState === "add" || actions.details.pkgState === "remove"
        text: qsTr("Undo")
        icon.name: "edit-undo"

        onClicked: actions.details.changes.unstage(Places.changeKey(actions.details.attr, actions.details.specialisation))
    }

    LabelButton {
        objectName: "normalPackage"
        visible: actions.details.source.length > 0 && actions.details.pkgState === "managed"
        text: qsTr("Use the Normal Package")
        icon.name: "edit-undo"

        onClicked: actions.details.stage(true)
    }

    LabelButton {
        id: tryButton

        objectName: "tryPackage"
        visible: !!actions.details.meta.mainProgram
        text: qsTr("Try It")
        icon.name: "media-playback-start"
        Controls.ToolTip.visible: tryButton.hovered || tryButton.visualFocus
        Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
        Controls.ToolTip.text: qsTr("Run it without installing: apps open as a window, command-line tools in a terminal with the package available")

        onClicked: actions.details.tryPackage()
    }

    LabelButton {
        id: homepageButton

        objectName: "packageHomepage"
        visible: actions.details.homepage.length > 0
        text: qsTr("Homepage")
        icon.name: "internet-services"
        Controls.ToolTip.visible: homepageButton.hovered || homepageButton.visualFocus
        Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
        Controls.ToolTip.text: Helpers.richText(actions.details.homepage)

        onClicked: actions.details.app.openExternal(actions.details.homepage)
    }

    Controls.Label {
        visible: actions.details.pkgState === "" && Places.isInstalled(actions.details.info, actions.details.specialisation)
        height: tryButton.height
        verticalAlignment: Text.AlignVCenter
        text: qsTr("Installed by your configuration")
        opacity: 0.75
    }
}
