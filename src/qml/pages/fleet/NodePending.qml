import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "status.js" as Status

ColumnLayout {
    id: section

    // Null while the commit of the node is not known.
    property var pending: null
    readonly property var commits: (section.pending || {}).commits || []
    readonly property int behind: (section.pending || {}).behind || 0
    readonly property int unlisted: section.behind - section.commits.length

    visible: headline.text.length > 0
    spacing: Kirigami.Units.smallSpacing

    Controls.Label {
        Layout.fillWidth: true
        text: qsTr("Commits")
        font.bold: true
    }

    Controls.Label {
        id: headline

        objectName: "nodePending"
        Layout.fillWidth: true
        text: Status.pendingText(section.pending)
        wrapMode: Text.Wrap
    }

    Controls.Label {
        objectName: "nodePendingCommits"
        Layout.fillWidth: true
        visible: section.commits.length > 0
        textFormat: Text.PlainText
        text: section.commits.map(each => each.commit + " " + each.subject).join("\n")
        font.family: Kirigami.Theme.fixedWidthFont.family
        wrapMode: Text.Wrap
    }

    Controls.Label {
        objectName: "nodePendingMore"
        Layout.fillWidth: true
        visible: section.unlisted > 0
        text: section.unlisted === 1 ? qsTr("and 1 more") : qsTr("and %1 more").arg(section.unlisted)
        opacity: 0.75
    }
}
