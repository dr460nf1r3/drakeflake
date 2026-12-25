pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: list

    required property var app
    required property var plan

    // A layout keeps the height of one that has become empty.
    visible: list.plan.length > 0
    spacing: Kirigami.Units.largeSpacing

    Repeater {
        model: list.plan

        delegate: ColumnLayout {
            id: change

            required property var modelData
            readonly property string hosts: change.modelData.hosts ?? ""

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

            Controls.Label {
                objectName: "changedHosts"
                Layout.fillWidth: true
                visible: change.hosts.length > 0
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                opacity: 0.75
                font: Kirigami.Theme.smallFont
                text: change.modelData.incomplete ? qsTr("Used by: %1. Other hosts can use it too.").arg(change.hosts) : qsTr("Used by: %1").arg(change.hosts)
            }

            CodeBlock {
                Layout.fillWidth: true
                language: "Diff"
                themeName: list.app.highlightTheme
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
