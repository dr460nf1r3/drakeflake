import QtQuick
import QtQuick.Controls as Controls

Controls.Label {
    id: label

    required property var running
    // The version of the real machine does not belong in the guide.
    property bool hideVersion: false

    visible: label.running !== null
    text: label.running ? [qsTr("Generation %1").arg(label.running.id), label.hideVersion ? "" : label.running.version].filter(part => part && part.length > 0).join(" · ") : ""
    textFormat: Text.PlainText
    horizontalAlignment: Text.AlignHCenter
    elide: Text.ElideRight
    opacity: 0.75
}
