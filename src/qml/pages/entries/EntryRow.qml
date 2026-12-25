pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../optiondetails"

Controls.ItemDelegate {
    id: row

    required property var modelData
    // What can be done in the files of the user. Null until they were read.
    property var place: null
    readonly property bool own: row.modelData.locations.length > 0

    signal opened(string option)
    signal locationOpened(string file, int line)
    signal removeRequested(var row)
    signal ownRemovalRequested(string option)
    signal restoreRequested(string option)
    signal discardRequested(string option)

    highlighted: false
    Accessible.name: row.modelData.label

    background: SelectionBackground {
        selected: row.ListView.isCurrentItem
        hovered: row.hovered
    }
    contentItem: RowLayout {
        spacing: Kirigami.Units.largeSpacing

        ColumnLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Controls.Label {
                Layout.fillWidth: true
                textFormat: Text.PlainText
                text: row.modelData.label
                font.family: Kirigami.Theme.fixedWidthFont.family
                font.bold: true
                wrapMode: Text.WrapAnywhere
            }

            Flow {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Tag {
                    visible: row.own
                    text: qsTr("set in your configuration")
                    tone: "positive"
                }

                Tag {
                    visible: row.modelData.managed
                    text: qsTr("managed")
                    tone: "positive"
                }

                Tag {
                    visible: row.modelData.staged
                    text: qsTr("staged")
                    tone: "warning"
                }

                Tag {
                    visible: row.modelData.removed
                    text: row.modelData.managed || row.modelData.staged ? qsTr("staged reset") : qsTr("removal staged")
                    tone: "warning"
                }

                Tag {
                    visible: row.modelData.drafts > 0
                    text: qsTr("not staged")
                    tone: "warning"
                }

                Tag {
                    visible: !row.own && !row.modelData.managed && row.modelData.evaluated && !row.modelData.removed
                    text: qsTr("set by a module")
                }
            }

            LocationList {
                Layout.fillWidth: true
                visible: row.own
                locations: row.modelData.locations

                onOpened: (file, line) => row.locationOpened(file, line)
            }

            EntryHint {
                objectName: "entryOwnHint"
                text: row.place?.removal ?? ""
            }

            Flow {
                Layout.fillWidth: true
                visible: row.place !== null || row.modelData.managed || row.modelData.staged || row.modelData.removed || row.modelData.drafts > 0
                spacing: Kirigami.Units.smallSpacing

                LabelButton {
                    objectName: "removeEntry"
                    visible: row.modelData.managed || row.modelData.staged
                    text: row.modelData.risk === "none" ? qsTr("Remove") : qsTr("Remove…")
                    icon.name: "edit-delete"

                    onClicked: row.removeRequested(row.modelData)
                }

                RemoveOwnButton {
                    place: row.place

                    onClicked: row.ownRemovalRequested(row.modelData.option)
                }

                LabelButton {
                    visible: row.modelData.staged || row.modelData.removed
                    text: qsTr("Unstage")
                    icon.name: "edit-undo"

                    onClicked: row.restoreRequested(row.modelData.option)
                }

                LabelButton {
                    objectName: "discardEntry"
                    visible: row.modelData.drafts > 0
                    text: qsTr("Discard Input")
                    icon.name: "document-revert"

                    onClicked: row.discardRequested(row.modelData.option)
                }
            }
        }

        Kirigami.Icon {
            source: "go-next"
            Layout.preferredWidth: Kirigami.Units.iconSizes.small
            Layout.preferredHeight: Kirigami.Units.iconSizes.small
            opacity: 0.5
        }
    }

    onClicked: row.opened(row.modelData.option)
}
