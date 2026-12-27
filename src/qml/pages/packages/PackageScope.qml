pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "places.js" as Places

ColumnLayout {
    id: scope

    required property var changes
    required property var users
    required property string place
    property bool specialisationsAllowed: true
    property bool shown: true

    signal picked(string place)

    Layout.fillWidth: true
    visible: scope.shown && (scope.specialisationsAllowed || scope.users.length > 0)
    spacing: Kirigami.Units.smallSpacing

    RowLayout {
        spacing: Kirigami.Units.largeSpacing

        FieldLabel {
            Layout.alignment: Qt.AlignLeft | Qt.AlignVCenter
            Layout.topMargin: 0
            text: qsTr("Applies to:")
        }

        ScopePicker {
            objectName: "packageScopeBox"
            Layout.minimumWidth: Kirigami.Units.gridUnit * 14
            changes: scope.changes
            specialisation: Places.isSpecialisation(scope.place) ? scope.place : ""
            specialisationsAllowed: scope.specialisationsAllowed
            general: [
                {
                    value: "",
                    label: qsTr("The whole system")
                }
            ].concat(scope.users.map(user => ({
                        value: user.place,
                        label: qsTr("User %1").arg(user.name)
                    })))
            generalValue: scope.place
            purpose: qsTr("Applies to")

            onGeneralPicked: place => scope.picked(place)
            onSpecialisationPicked: name => scope.picked(name)
        }
    }

    Controls.Label {
        objectName: "wholeSystemOnly"
        Layout.fillWidth: true
        visible: scope.place.length > 0
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: qsTr("A package from another channel or a pull request always applies to the whole system. Choose that to take one.")
    }
}
