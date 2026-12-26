pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../../components"

Flow {
    id: chips

    required property var packages

    signal removeRequested(string attr)

    spacing: Kirigami.Units.largeSpacing

    Repeater {
        model: chips.packages

        delegate: Row {
            id: chip

            required property string modelData

            spacing: Kirigami.Units.smallSpacing

            Tag {
                anchors.verticalCenter: parent.verticalCenter
                text: chip.modelData
            }

            IconButton {
                objectName: "removePackage"
                text: qsTr("Remove %1").arg(chip.modelData)
                icon.name: "list-remove"

                onClicked: chips.removeRequested(chip.modelData)
            }
        }
    }
}
