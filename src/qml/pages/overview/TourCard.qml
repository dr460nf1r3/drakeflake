pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/tour.js" as Steps

Kirigami.AbstractCard {
    id: card

    required property var app
    readonly property var tour: card.app.tour
    readonly property bool interrupted: card.tour.saved.status === "running"
    readonly property int step: Math.max(0, Steps.names.indexOf(card.tour.saved.step))

    visible: card.tour.offered

    contentItem: ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        Controls.Label {
            objectName: "tourCardText"
            Layout.fillWidth: true
            text: card.interrupted ? qsTr("You stopped the tour at step %1 of %2: %3.").arg(card.step + 1).arg(Steps.names.length).arg(Steps.title(Steps.names[card.step])) : qsTr("New here? A short tour changes one setting with you, from finding it to the place where you apply it. The tour itself applies nothing.")
            wrapMode: Text.Wrap
        }

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            LabelButton {
                objectName: "takeTour"
                text: card.interrupted ? qsTr("Continue the Tour") : qsTr("Take the Tour")
                icon.name: "go-next"
                highlighted: true

                onClicked: card.tour.start()
            }

            LabelButton {
                objectName: "declineTour"
                text: qsTr("No Thanks")

                onClicked: card.tour.decline()
            }
        }
    }
}
