pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Controls.ItemDelegate {
    id: row

    required property int index
    required property string name
    required property string summary
    required property string value
    required property string defined_in
    required property bool read_only
    required property bool has_entries
    required property var changes
    property string prefix: ""
    readonly property string stagedState: {
        void row.changes.revision;
        return row.changes.option_state(row.name);
    }

    signal opened(string name)
    signal entriesRequested(string name)

    width: ListView.view ? ListView.view.width : implicitWidth
    highlighted: false
    Controls.ToolTip.visible: row.hovered && (valueLabel.truncated || row.summary.length > 0)
    Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
    Controls.ToolTip.text: (row.summary.length > 0 ? Helpers.richText(row.summary) + "<br>" : "") + Helpers.richText(valueLabel.text)

    background: SelectionBackground {
        selected: row.ListView.isCurrentItem
        hovered: row.hovered
    }
    contentItem: RowLayout {
        spacing: Kirigami.Units.largeSpacing

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 0

            Controls.Label {
                objectName: "configuredName"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                text: row.prefix.length > 0 && row.name.startsWith(row.prefix) ? row.name.slice(row.prefix.length) : row.name
                font.family: Kirigami.Theme.fixedWidthFont.family
                font.bold: true
                wrapMode: Text.WrapAnywhere
            }

            Controls.Label {
                id: valueLabel

                Layout.fillWidth: true
                visible: text.length > 0
                textFormat: Text.PlainText
                text: row.value.length > 0 ? "= " + row.value : ""
                font.family: Kirigami.Theme.fixedWidthFont.family
                color: Kirigami.Theme.linkColor
                elide: Text.ElideRight
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Kirigami.Icon {
                    visible: row.defined_in.length > 0
                    source: "document-open-folder"
                    Layout.preferredWidth: Kirigami.Units.iconSizes.small
                    Layout.preferredHeight: Kirigami.Units.iconSizes.small
                    opacity: 0.6
                }

                Controls.Label {
                    Layout.fillWidth: true
                    visible: row.defined_in.length > 0
                    textFormat: Text.PlainText
                    text: row.defined_in
                    font: Kirigami.Theme.smallFont
                    opacity: 0.75
                    elide: Text.ElideMiddle
                }

                Tag {
                    visible: row.stagedState === "managed"
                    text: qsTr("managed")
                    tone: "positive"
                }

                Tag {
                    visible: row.stagedState === "set" || row.stagedState === "reset"
                    text: row.stagedState === "set" ? qsTr("staged") : qsTr("staged reset")
                    tone: "warning"
                }

                Tag {
                    objectName: "readOnlyTag"
                    visible: row.read_only
                    text: qsTr("read-only")
                }
            }
        }

        LabelButton {
            objectName: "rowEntries"
            visible: row.has_entries
            text: qsTr("Edit Entries…")
            icon.name: "document-edit"

            onClicked: row.entriesRequested(row.name)
        }

        Kirigami.Icon {
            source: "go-next"
            Layout.preferredWidth: Kirigami.Units.iconSizes.small
            Layout.preferredHeight: Kirigami.Units.iconSizes.small
            opacity: 0.5
        }
    }

    onClicked: row.opened(row.name)
}
