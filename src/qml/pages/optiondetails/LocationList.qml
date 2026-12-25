pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: list

    required property var locations
    // By file, whether the setting can be changed there.
    property var places: ({})

    signal opened(string file, int line)
    signal changeRequested(var location, string input)

    spacing: 0

    Controls.Label {
        text: qsTr("Set in:")
        opacity: 0.75
        font: Kirigami.Theme.smallFont
    }

    Repeater {
        model: list.locations

        delegate: ColumnLayout {
            id: location

            required property var modelData
            readonly property var place: list.places[location.modelData.file] ?? null
            readonly property bool own: location.modelData.local && location.place !== null && !location.place.generated

            Layout.fillWidth: true
            spacing: 0

            RowLayout {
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

                LabelButton {
                    objectName: "changeInFile"
                    visible: location.own
                    enabled: location.own && location.place.refusal.length === 0
                    text: qsTr("Change in This File…")
                    icon.name: "document-edit"

                    onClicked: list.changeRequested(location.modelData, location.place.input)
                }
            }

            Controls.Label {
                objectName: "changeRefusal"
                Layout.fillWidth: true
                visible: location.own && text.length > 0
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                opacity: 0.75
                font: Kirigami.Theme.smallFont
                text: location.own ? location.place.refusal : ""
            }
        }
    }
}
