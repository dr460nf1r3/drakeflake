pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: row

    required property var modelData
    required property string host

    spacing: 0

    Controls.Label {
        Layout.fillWidth: true
        textFormat: Text.PlainText
        wrapMode: Text.WrapAnywhere
        text: row.modelData.key
        font.family: Kirigami.Theme.fixedWidthFont.family
    }

    Flow {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        Tag {
            visible: row.modelData.host
            text: qsTr("set for %1").arg(row.host)
            tone: "info"
        }

        Tag {
            visible: row.modelData.here
            text: qsTr("Nix on this machine")
            tone: "positive"
        }
    }
}
