import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../main/helpers.js" as Helpers

ColumnLayout {
    id: row

    required property var commit
    property string body: ""
    property string place: ""

    spacing: 0

    Controls.Label {
        objectName: "rescueSubject"
        Layout.fillWidth: true
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        text: row.commit.subject.length > 0 ? row.commit.subject : qsTr("Commit %1, which git no longer knows").arg(row.commit.short)
    }

    Controls.Label {
        Layout.fillWidth: true
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: [row.commit.short, Helpers.formatDate(row.commit.date), row.place].filter(part => part.length > 0).join(" · ")
    }

    Controls.Label {
        Layout.fillWidth: true
        visible: row.body.length > 0
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        text: row.body
    }
}
