pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../main/kinds.js" as Kinds

RowLayout {
    id: checkStatus

    required property string check
    required property string message
    readonly property color tone: checkStatus.check === Kinds.checkOk ? Kirigami.Theme.positiveTextColor : checkStatus.check === Kinds.checkInvalid || checkStatus.check === Kinds.checkFailed ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.textColor

    spacing: Kirigami.Units.smallSpacing

    Kirigami.Icon {
        objectName: "checkIcon"
        implicitWidth: Kirigami.Units.iconSizes.small
        implicitHeight: implicitWidth
        source: checkStatus.check === Kinds.checkOk ? "dialog-ok" : checkStatus.check === Kinds.checkPending ? "view-refresh" : checkStatus.check === Kinds.checkUnknown ? "help-hint" : "dialog-cancel"
        color: checkStatus.tone
    }

    Controls.Label {
        objectName: "checkMessage"
        Layout.fillWidth: true
        textFormat: Text.PlainText
        text: checkStatus.message.split("\n")[0]
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        color: checkStatus.tone
    }
}
