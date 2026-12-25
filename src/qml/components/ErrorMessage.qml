import org.kde.kirigami as Kirigami

import "../main/helpers.js" as Helpers

Kirigami.InlineMessage {
    id: message

    property string problem: ""
    property list<string> problems: message.problem.length > 0 ? [message.problem] : []

    visible: message.problems.length > 0
    type: Kirigami.MessageType.Error
    text: Helpers.richLines(message.problems)
}
