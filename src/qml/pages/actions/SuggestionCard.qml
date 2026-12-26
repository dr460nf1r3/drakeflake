pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

Kirigami.AbstractCard {
    id: card

    required property string title
    required property string description
    // A name of the system that belongs to the text.
    property string code: ""
    property string symbol: "help-hint"
    property color symbolColor: Kirigami.Theme.highlightColor
    // Without a text there is no button.
    property alias button: button

    signal followed

    contentItem: RowLayout {
        spacing: Kirigami.Units.largeSpacing

        Kirigami.Icon {
            source: card.symbol
            isMask: true
            color: card.symbolColor
            Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
            Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
            Layout.alignment: Qt.AlignTop
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 0

            Controls.Label {
                objectName: "cardTitle"
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                textFormat: Text.PlainText
                font.bold: true
                text: card.title
            }

            Controls.Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                textFormat: Text.PlainText
                opacity: 0.85
                text: card.description
            }

            Controls.Label {
                objectName: "cardCode"
                Layout.fillWidth: true
                visible: card.code.length > 0
                wrapMode: Text.WrapAnywhere
                textFormat: Text.PlainText
                font.family: Kirigami.Theme.fixedWidthFont.family
                text: card.code
            }
        }

        LabelButton {
            id: button

            Layout.alignment: Qt.AlignVCenter
            visible: button.text.length > 0

            onClicked: card.followed()
        }
    }
}
