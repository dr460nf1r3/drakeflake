pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var checkup: page.app.checkupModel
    readonly property var plan: page.checkup.plan

    title: qsTr("Review Fixes")

    actions: [
        Kirigami.Action {
            objectName: "applyFixes"
            text: page.plan.length === 1 ? qsTr("Change 1 File") : qsTr("Change %1 Files").arg(page.plan.length)
            icon.name: "document-save"
            visible: page.plan.length > 0
            enabled: !page.app.systemModel.running

            onTriggered: {
                page.checkup.apply_plan();
                page.app.pageStack.removePage(page);
            }
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: {
                page.checkup.drop_plan();
                page.app.pageStack.removePage(page);
            }
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        LoadingMessage {
            objectName: "fixesPlaceholder"
            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.gridUnit * 4
            visible: page.plan.length === 0
            busy: page.checkup.planning
            icon.name: page.checkup.planning ? "" : "data-error"
            text: page.checkup.planning ? qsTr("Preparing the changes…") : qsTr("Nothing can be changed")
            explanation: page.checkup.planning ? "" : Helpers.richText(page.checkup.error)
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.plan.length > 0
            wrapMode: Text.Wrap
            text: qsTr("The changes are not committed. When flake.nix changes, Nix brings flake.lock in line with it.")
        }

        Repeater {
            model: page.plan

            delegate: ColumnLayout {
                id: change

                required property var modelData

                objectName: "fileChange"
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Controls.Label {
                    objectName: "changedFile"
                    Layout.fillWidth: true
                    textFormat: Text.PlainText
                    wrapMode: Text.WrapAnywhere
                    font.family: Kirigami.Theme.fixedWidthFont.family
                    font.bold: true
                    text: change.modelData.file
                }

                CodeBlock {
                    Layout.fillWidth: true
                    language: "Diff"
                    themeName: page.app.highlightTheme
                    text: change.modelData.diff
                }

                Controls.Label {
                    objectName: "moreLines"
                    visible: change.modelData.more > 0
                    opacity: 0.75
                    font: Kirigami.Theme.smallFont
                    text: qsTr("… and %1 more lines").arg(change.modelData.more)
                }
            }
        }
    }
}
