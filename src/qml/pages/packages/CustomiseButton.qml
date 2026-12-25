pragma ComponentBehavior: Bound

import QtQuick

import "../../components"
import "../entries/open.js" as Pages

LabelButton {
    id: button

    required property var details

    objectName: "customisePackage"
    visible: button.details.app.systemModel.capabilities.whole_system
    // A package from another source is built from that source.
    enabled: button.details.attr.length > 0 && button.details.source.length === 0 && button.details.specialisation.length === 0
    text: qsTr("Customise…")
    icon.name: "configure"

    onClicked: Pages.push(button.details.app, "../CustomisePage.qml", {
        app: button.details.app,
        attr: button.details.attr
    })
}
