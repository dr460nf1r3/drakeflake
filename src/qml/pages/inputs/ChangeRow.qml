pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

RowLayout {
    id: row

    required property string name
    required property string from
    required property string to
    property bool built: false

    Layout.fillWidth: true
    spacing: Kirigami.Units.largeSpacing

    Controls.Label {
        id: nameLabel

        readonly property real wanted: Math.max(Kirigami.Units.gridUnit * 14, Math.ceil(nameLabel.implicitWidth))

        Layout.fillWidth: true
        Layout.minimumWidth: Kirigami.Units.gridUnit * 8
        Layout.preferredWidth: nameLabel.wanted
        Layout.maximumWidth: nameLabel.wanted
        textFormat: Text.PlainText
        text: row.name
        elide: Text.ElideRight
        font.family: Kirigami.Theme.fixedWidthFont.family
        font.bold: true
    }

    Controls.Label {
        objectName: "changeText"
        Layout.fillWidth: true
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        text: row.from.length > 0 ? row.from + " → " + row.to : row.to
    }

    Tag {
        objectName: "builtTag"
        visible: row.built
        text: qsTr("built here")
        tone: "warning"
    }
}
