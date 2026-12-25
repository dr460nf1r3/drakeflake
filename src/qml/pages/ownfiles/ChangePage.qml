pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "open.js" as OwnFiles

Kirigami.ScrollablePage {
    id: page

    required property var app
    required property var info
    required property var location
    required property string input
    property string editText: page.input
    readonly property string problem: page.app.changeModel.validate(page.info.type, page.editText, "typed")
    readonly property bool written: OwnFiles.isWritten(page.app.ownFilesModel.view.outcome.state)

    title: qsTr("Change in This File")

    actions: [
        Kirigami.Action {
            objectName: "showOwnChange"
            text: qsTr("Show the Change…")
            icon.name: "document-preview"
            enabled: page.problem.length === 0 && page.editText !== page.input

            onTriggered: {
                page.app.ownFilesModel.plan_change(page.info.name, page.info.type, page.location.file, page.editText);
                OwnFiles.review(page.app);
            }
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]

    onWrittenChanged: if (page.written)
        page.app.pageStack.removePage(page)

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Kirigami.Heading {
            Layout.fillWidth: true
            level: 2
            textFormat: Text.PlainText
            wrapMode: Text.WrapAnywhere
            text: page.info.name
        }

        Controls.Label {
            objectName: "changePlace"
            Layout.fillWidth: true
            textFormat: Text.PlainText
            wrapMode: Text.WrapAnywhere
            opacity: 0.75
            text: qsTr("%1, line %2").arg(page.location.display).arg(page.location.line)
        }

        ValueEditor {
            Layout.fillWidth: true
            info: page.info
            text: page.editText

            onEdited: text => page.editText = text
        }

        ErrorMessage {
            Layout.fillWidth: true
            problem: page.editText !== page.input ? page.problem : ""
        }
    }
}
