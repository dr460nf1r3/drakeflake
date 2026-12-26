pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: fields

    required property bool watchFlake

    signal watchFlakeChosen(bool checked)

    spacing: Kirigami.Units.smallSpacing

    Controls.CheckBox {
        id: watchBox

        text: qsTr("Evaluate when the flake changes")
        checked: fields.watchFlake

        onToggled: fields.watchFlakeChosen(watchBox.checked)
    }

    Controls.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        textFormat: Text.PlainText
        text: qsTr("Needs the tray icon. It re-reads the options and values after each change of the flake.")
    }
}
