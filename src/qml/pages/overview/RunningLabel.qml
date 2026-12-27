import QtQuick
import QtQuick.Controls as Controls

Controls.Label {
    id: label

    required property var running
    property bool wholeSystem: true
    // The version of the real machine does not belong in the guide.
    property bool hideVersion: false

    objectName: "runningLabel"
    visible: label.running?.of_this_host === true && (label.wholeSystem || label.running.id !== null)
    text: label.visible ? [label.running.id === null ? qsTr("The running system is no generation") : qsTr("Generation %1").arg(label.running.id), label.hideVersion ? "" : label.running.version].filter(part => part && part.length > 0).join(" · ") : ""
    textFormat: Text.PlainText
    horizontalAlignment: Text.AlignHCenter
    elide: Text.ElideRight
    opacity: 0.75
}
