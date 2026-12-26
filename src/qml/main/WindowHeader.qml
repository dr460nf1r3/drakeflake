pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../components"

// What concerns the whole window, above every page.
Item {
    id: header

    required property bool outdated
    required property var consoleModel
    required property real contentX
    required property real windowWidth
    required property real topClearance
    readonly property alias question: questionBar

    visible: header.outdated || questionBar.asking
    height: header.visible ? messages.implicitHeight + header.topClearance : 0

    Column {
        id: messages

        x: header.contentX
        y: header.topClearance
        width: header.windowWidth

        Kirigami.InlineMessage {
            width: messages.width
            visible: header.outdated
            position: Kirigami.InlineMessage.Position.Header
            type: Kirigami.MessageType.Error
            text: qsTr("This program is older than its interface files, so some pages will not work. Rebuild it (cargo build) or start the matching version.")
        }

        QuestionBar {
            id: questionBar

            width: messages.width
            consoleModel: header.consoleModel
        }
    }
}
