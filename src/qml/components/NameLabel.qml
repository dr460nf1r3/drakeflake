pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../main/helpers.js" as Helpers

Controls.Label {
    id: label

    property string name: ""

    text: Helpers.breakable(label.name)
    textFormat: Text.PlainText
    wrapMode: Text.Wrap
    font.family: Kirigami.Theme.fixedWidthFont.family
    font.bold: true
    Accessible.name: label.name
}
