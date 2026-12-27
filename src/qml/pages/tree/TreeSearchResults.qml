pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ListView {
    id: results

    required property var app
    required property var options
    required property string prefix

    signal entriesRequested(string name)

    function showName(name: string): string {
        return results.prefix.length > 0 && name.startsWith(results.prefix) ? name.slice(results.prefix.length) : name;
    }

    currentIndex: -1
    reuseItems: true

    delegate: Controls.ItemDelegate {
        id: hit

        required property var modelData
        required property int index
        readonly property string name: hit.modelData.name
        readonly property string value: hit.modelData.value ?? ""

        width: ListView.view.width
        highlighted: false
        Accessible.name: results.showName(hit.name)

        background: SelectionBackground {
            selected: hit.ListView.isCurrentItem
            hovered: hit.hovered
            focused: hit.activeFocus
        }
        contentItem: RowLayout {
            spacing: Kirigami.Units.largeSpacing

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                NameLabel {
                    Layout.fillWidth: true
                    name: results.showName(hit.name)
                }

                Controls.Label {
                    objectName: "hitSummary"
                    Layout.fillWidth: true
                    visible: text.length > 0
                    text: hit.modelData.summary ?? ""
                    textFormat: Text.PlainText
                    opacity: 0.75
                    elide: Text.ElideRight
                    maximumLineCount: 2
                    wrapMode: Text.Wrap
                }

                Flow {
                    Layout.fillWidth: true
                    Layout.topMargin: Kirigami.Units.smallSpacing
                    visible: hit.value.length > 0

                    Tag {
                        text: "= " + hit.value
                        tone: "info"
                    }
                }
            }

            LabelButton {
                objectName: "rowEntries"
                visible: hit.modelData.has_entries === true
                text: qsTr("Edit Entries…")
                icon.name: "document-edit"

                onClicked: results.entriesRequested(hit.name)
            }
        }

        onClicked: {
            results.currentIndex = hit.index;
            results.app.showOption(hit.name, results.options);
        }
    }

    ClearSelection {
        view: results
    }

    Kirigami.PlaceholderMessage {
        anchors.centerIn: parent
        width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
        visible: results.count === 0
        icon.name: "search"
        text: qsTr("No matching options")
        explanation: qsTr("Try fewer or different words.")
    }
}
