pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: scope

    required property var changes
    required property string specialisation

    signal picked(string specialisation)

    spacing: Kirigami.Units.smallSpacing

    RowLayout {
        spacing: Kirigami.Units.largeSpacing

        FieldLabel {
            text: qsTr("Applies to:")
        }

        ScopePicker {
            objectName: "packageScopeBox"
            Layout.minimumWidth: Kirigami.Units.gridUnit * 12
            changes: scope.changes
            specialisation: scope.specialisation
            general: [
                {
                    value: "",
                    label: qsTr("The whole system")
                }
            ]
            generalValue: ""
            purpose: qsTr("Applies to")

            onGeneralPicked: scope.picked("")
            onSpecialisationPicked: name => scope.picked(name)
        }
    }

    Controls.Label {
        objectName: "wholeSystemOnly"
        Layout.fillWidth: true
        visible: scope.specialisation.length > 0
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: qsTr("A package from another channel or a pull request always applies to the whole system. Choose that to take one.")
    }
}
