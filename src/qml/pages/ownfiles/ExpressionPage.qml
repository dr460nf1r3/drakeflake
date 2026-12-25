pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "open.js" as OwnFiles

Kirigami.ScrollablePage {
    id: page

    required property var app
    required property string option
    required property var location
    required property string expression
    property string editText: page.expression
    readonly property string problem: page.app.changeModel.validate("", page.editText, "expression")
    readonly property bool written: OwnFiles.isWritten(page.app.ownFilesModel.view.outcome.state)

    title: qsTr("Edit the Expression")

    actions: [
        Kirigami.Action {
            objectName: "showOwnExpression"
            text: qsTr("Show the Change…")
            icon.name: "document-preview"
            enabled: page.problem.length === 0 && page.editText !== page.expression

            onTriggered: {
                page.app.ownFilesModel.plan_expression(page.option, page.location.file, page.editText);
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
            text: page.option
        }

        Controls.Label {
            objectName: "expressionPlace"
            Layout.fillWidth: true
            textFormat: Text.PlainText
            wrapMode: Text.WrapAnywhere
            opacity: 0.75
            text: Helpers.fill(qsTr("%1, line %2"), page.location.display, page.location.line)
        }

        MultiLineField {
            id: field

            objectName: "ownExpression"
            Layout.fillWidth: true
            purpose: qsTr("Nix expression")
            font.family: Kirigami.Theme.fixedWidthFont.family

            // Assigned (not bound) while not editing, so typing keeps the cursor.
            Binding on text {
                when: !field.editing
                value: page.editText
                restoreMode: Binding.RestoreNone
            }

            onTextEdited: text => page.editText = text
        }

        ErrorMessage {
            Layout.fillWidth: true
            problem: page.editText !== page.expression ? page.problem : ""
        }

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            text: qsTr("Written as typed. Names of the file, such as function arguments, can be used.")
        }
    }
}
