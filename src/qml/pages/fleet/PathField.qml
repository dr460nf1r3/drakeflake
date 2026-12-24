pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

// A path typed by hand or chosen in the file chooser.
RowLayout {
    id: field

    property string text: ""
    property string placeholderText: ""
    property string label: ""

    signal textEdited(string text)
    signal chooseRequested

    Layout.fillWidth: true
    spacing: Kirigami.Units.smallSpacing

    Controls.TextField {
        id: input

        Layout.fillWidth: true
        Layout.minimumWidth: Kirigami.Units.gridUnit * 10
        text: field.text
        placeholderText: field.placeholderText
        Accessible.name: field.label

        onTextEdited: field.textEdited(input.text)
    }

    IconButton {
        objectName: field.objectName + "Choose"
        text: qsTr("Choose…")
        icon.name: "document-open-folder"
        Accessible.name: field.label.length > 0 ? qsTr("Choose: %1").arg(field.label) : text

        onClicked: field.chooseRequested()
    }
}
