pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls

import "../../components"
import "lists.js" as Lists
import "places.js" as Places

LabelButton {
    id: button

    required property var details
    readonly property string place: button.details.specialisation
    readonly property bool installed: Places.isInstalled(button.details.info, button.place)
    readonly property alias here: hereAction
    readonly property alias myFile: fileAction
    readonly property alias otherChannel: channelAction

    objectName: "addPackage"
    enabled: hereAction.enabled || fileAction.enabled || channelAction.enabled
    highlighted: hereAction.enabled
    text: qsTr("Add")
    icon.name: "arrow-down"
    // The arrow follows the name, as in the other dropdowns.
    LayoutMirroring.enabled: true
    LayoutMirroring.childrenInherit: false
    Accessible.role: Accessible.ButtonMenu

    onClicked: menu.popup(button, 0, button.height)

    Controls.Menu {
        id: menu

        Controls.Action {
            id: hereAction

            enabled: button.details.pkgState === "" && !button.installed
            text: Places.addLabel(button.place, button.details.app.systemModel.capabilities.whole_system)
            icon.name: "list-add"

            onTriggered: button.details.stage(true)
        }

        Controls.Action {
            id: fileAction

            enabled: !Places.isSpecialisation(button.place) && Lists.canAdd(button.details, button.installed)
            text: qsTr("Add to My File…")
            icon.name: "document-edit"

            onTriggered: Lists.add(button.details.app, button.details.attr, button.place)
        }

        Controls.Action {
            id: channelAction

            enabled: button.place.length === 0
            text: qsTr("Take From Another Channel…")
            icon.name: "vcs-merge-request"

            onTriggered: button.details.pinSheet.showPackage(button.details.attr)
        }
    }
}
