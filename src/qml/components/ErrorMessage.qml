import org.kde.kirigami as Kirigami

import "../main/helpers.js" as Helpers

Kirigami.InlineMessage {
    id: message

    property string problem: ""

    visible: message.problem.length > 0
    type: Kirigami.MessageType.Error
    text: Helpers.richText(message.problem)
}
