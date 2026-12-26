import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Kirigami.InlineMessage {
    id: message

    required property var app
    readonly property int behind: message.app.generationsModel.git_behind
    readonly property string upstream: Helpers.richText(message.app.generationsModel.git_status.upstream || "")

    objectName: "behindMessage"
    visible: message.behind > 0
    type: Kirigami.MessageType.Information
    text: message.behind === 1 ? qsTr("%1 has 1 commit that is not in your flake yet.").arg(message.upstream) : Helpers.fill(qsTr("%1 has %2 commits that are not in your flake yet."), message.upstream, message.behind)

    actions: Kirigami.Action {
        text: qsTr("Show Commits")
        icon.name: "view-history"

        onTriggered: message.app.showSection("history")
    }
}
