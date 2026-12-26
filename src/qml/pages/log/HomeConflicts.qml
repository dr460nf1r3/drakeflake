import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

// Home Manager never replaces a file it did not write itself.
Kirigami.InlineMessage {
    id: message

    required property var conflicts
    required property bool busy
    readonly property int listed: 10
    // Another try with backups fails again as long as one of these exists.
    readonly property var stuck: message.conflicts.links.length > 0 ? message.conflicts.links : message.conflicts.backups
    readonly property bool blocked: message.stuck.length > 0
    readonly property var files: message.blocked ? message.stuck : message.conflicts.files

    signal retryRequested

    function explanation(): string {
        if (message.conflicts.links.length > 0)
            return qsTr("Home Manager would have to replace links in your home, and it makes no backup of a link. Move these links away, then switch again:");
        if (message.blocked)
            return qsTr("Home Manager would have to replace files in your home, and a backup of them already exists. Move these backups away, then switch again:");
        return qsTr("Home Manager would have to replace these files in your home, so it changed nothing. Move them away, or try again and let it rename each one to end in .backup:");
    }

    objectName: "homeConflicts"
    position: Kirigami.InlineMessage.Position.Header
    visible: !message.busy && message.files.length > 0
    type: Kirigami.MessageType.Warning
    text: {
        const more = message.files.length - message.listed;
        const lines = [message.explanation()].concat(message.files.slice(0, message.listed));

        if (more > 0)
            lines.push(more === 1 ? qsTr("1 more is in the output below.") : qsTr("%1 more are in the output below.").arg(more));
        return Helpers.richLines(lines);
    }

    actions: Kirigami.Action {
        text: qsTr("Try Again with Backups")
        icon.name: "edit-copy"
        visible: !message.blocked

        onTriggered: message.retryRequested()
    }
}
