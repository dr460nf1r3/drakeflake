pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "states.js" as States

Controls.ItemDelegate {
    id: row

    required property string key
    required property string unit
    required property string description
    required property string active
    required property string sub
    required property bool of_user
    required property bool fresh
    required property var app
    readonly property var units: row.app.unitsModel
    readonly property bool open: row.units.opened.key === row.key

    signal actionRequested(string action)
    signal optionRequested(string name)
    signal definitionRequested(string name, string parentName)

    width: ListView.view ? ListView.view.width : implicitWidth
    Accessible.name: row.unit
    Accessible.description: [States.text(row), row.open ? qsTr("Expanded") : qsTr("Collapsed")].filter(text => text.length > 0).join(", ")

    background: SelectionBackground {
        selected: row.open
        hovered: row.hovered
        focused: row.activeFocus
    }
    contentItem: ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Kirigami.Icon {
                source: row.open ? "go-down" : "go-next"
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Kirigami.Units.iconSizes.small
                opacity: 0.6
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                Controls.Label {
                    objectName: "unitName"
                    Layout.fillWidth: true
                    textFormat: Text.PlainText
                    text: row.unit
                    elide: Text.ElideMiddle
                    font.family: Kirigami.Theme.fixedWidthFont.family
                    font.bold: true
                }

                Controls.Label {
                    objectName: "unitDescription"
                    Layout.fillWidth: true
                    visible: text.length > 0
                    textFormat: Text.PlainText
                    text: row.description
                    elide: Text.ElideRight
                    opacity: 0.75
                }
            }

            Tag {
                objectName: "unitFresh"
                visible: row.fresh
                text: qsTr("since the last switch")
                tone: "warning"
            }

            Tag {
                objectName: "unitOfUser"
                visible: row.of_user
                text: qsTr("your user")
            }

            Tag {
                objectName: "unitState"
                visible: row.active.length > 0
                text: States.text(row)
                tone: States.tone(row)
            }
        }

        Loader {
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.iconSizes.small + Kirigami.Units.largeSpacing
            Layout.bottomMargin: Kirigami.Units.smallSpacing
            active: row.open
            visible: active

            sourceComponent: UnitDetails {
                app: row.app
                unit: row.units.opened
                log: row.units.log

                onActionRequested: action => row.actionRequested(action)
                onOptionRequested: name => row.optionRequested(name)
                onDefinitionRequested: (name, parentName) => row.definitionRequested(name, parentName)
            }
        }
    }
}
