pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: list

    required property var locations
    // By file, what can be done with the setting there.
    property var places: ({})

    signal opened(string file, int line)
    signal changeRequested(var location, string input)
    signal expressionRequested(var location, string expression)
    signal removalRequested(var location)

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
            readonly property bool isExpression: location.own && typeof location.place.expression === "string"
            readonly property list<string> refusals: location.own ? [location.isExpression ? "" : location.place.refusal, location.place.removalRefusal ?? ""] : []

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
            }

            Flow {
                Layout.fillWidth: true
                visible: location.own
                spacing: Kirigami.Units.smallSpacing

                LabelButton {
                    objectName: "changeInFile"
                    visible: location.own && !location.isExpression
                    enabled: location.own && location.place.refusal.length === 0
                    text: qsTr("Change in This File…")
                    icon.name: "document-edit"

                    onClicked: list.changeRequested(location.modelData, location.place.input)
                }

                LabelButton {
                    objectName: "editExpression"
                    visible: location.isExpression
                    text: qsTr("Edit the Expression…")
                    icon.name: "document-edit"

                    onClicked: list.expressionRequested(location.modelData, location.place.expression)
                }

                LabelButton {
                    objectName: "removeFromFile"
                    enabled: location.own && !location.place.removalRefusal
                    text: qsTr("Remove from This File…")
                    icon.name: "edit-delete"

                    onClicked: list.removalRequested(location.modelData)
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
                text: location.refusals.filter((reason, index, all) => reason.length > 0 && all.indexOf(reason) === index).join("\n")
            }
        }
    }
}
