pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

ColumnLayout {
    id: list

    required property var locations

    signal opened(string file, int line)

    spacing: 0

    Controls.Label {
        text: qsTr("Set in:")
        opacity: 0.75
        font: Kirigami.Theme.smallFont
    }

    Repeater {
        model: list.locations

        delegate: RowLayout {
            id: location

            required property var modelData

            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Kirigami.LinkButton {
                id: link

                objectName: "locationLink"
                Layout.fillWidth: true
                Layout.maximumWidth: Math.ceil(link.implicitWidth) + 1
                horizontalAlignment: Text.AlignLeft
                elide: Text.ElideMiddle
                textFormat: Text.PlainText
                font.family: Kirigami.Theme.fixedWidthFont.family
                text: location.modelData.display + ":" + location.modelData.line
                Accessible.description: qsTr("Open in the editor")

                onClicked: list.opened(location.modelData.file, location.modelData.line)
            }

            Controls.Label {
                visible: !location.modelData.local
                textFormat: Text.PlainText
                text: qsTr("(flake input, read-only)")
            }

            Item {
                Layout.fillWidth: true
            }
        }
    }
}
