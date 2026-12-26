pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "states.js" as States

ColumnLayout {
    id: details

    required property var app
    required property var unit
    required property var log
    readonly property var units: details.app.unitsModel
    readonly property string about: States.details(details.unit)

    signal actionRequested(string action)
    signal optionRequested(string name)
    signal definitionRequested(string name, string parentName)

    spacing: Kirigami.Units.largeSpacing

    ErrorMessage {
        objectName: "unitError"
        Layout.fillWidth: true
        problem: details.unit.error ?? ""
    }

    Controls.Label {
        objectName: "unitAbout"
        Layout.fillWidth: true
        visible: details.about.length > 0
        textFormat: Text.PlainText
        text: details.about
        wrapMode: Text.Wrap
    }

    Flow {
        Layout.fillWidth: true
        visible: details.units.here
        spacing: Kirigami.Units.smallSpacing

        LabelButton {
            objectName: "unitShowLog"
            text: qsTr("Show Log")
            icon.name: "text-x-log"
            visible: details.log.state === undefined

            onClicked: details.units.show_log()
        }

        Repeater {
            model: details.unit.actions

            // A Breeze button that is a delegate itself logs a TypeError when the list changes.
            delegate: Row {
                id: offer

                required property string modelData

                LabelButton {
                    objectName: "unitAction_" + offer.modelData
                    text: States.actionText(offer.modelData, details.unit)
                    icon.name: States.actionIcon(offer.modelData)
                    enabled: !details.app.systemModel.running

                    onClicked: details.actionRequested(offer.modelData)
                }
            }
        }
    }

    Loader {
        Layout.fillWidth: true
        active: details.log.state !== undefined
        visible: active

        sourceComponent: UnitLog {
            log: details.log
        }
    }

    UnitOrigin {
        Layout.fillWidth: true
        visible: details.units.definitions_error.length === 0
        found: details.unit.origin
        ofUser: details.unit.of_user === true

        onOptionRequested: name => details.optionRequested(name)
        onDefinitionRequested: (name, parentName) => details.definitionRequested(name, parentName)
        onFileRequested: (file, line) => details.app.optionModel.open_in_editor(file, line)
    }
}
