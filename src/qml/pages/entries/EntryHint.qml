import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Controls.Label {
    id: hint

    Layout.fillWidth: true
    visible: hint.text.length > 0
    textFormat: Text.PlainText
    wrapMode: Text.Wrap
    font: Kirigami.Theme.smallFont
    opacity: 0.75
}
