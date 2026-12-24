pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "sources.js" as Sources

Controls.Control {
    id: row

    required property var source
    // The newest commit of the last check. Empty when there was none.
    required property string newest
    required property bool busy
    readonly property bool outdated: row.newest.length > 0 && row.newest !== row.source.rev

    signal updateRequested
    signal removeRequested
    signal linkOpened(string link)

    padding: Kirigami.Units.largeSpacing

    background: Item {
        Kirigami.Separator {
            anchors {
                left: parent.left
                right: parent.right
                bottom: parent.bottom
            }
        }
    }
    contentItem: RowLayout {
        spacing: Kirigami.Units.largeSpacing

        ColumnLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Flow {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Controls.Label {
                    objectName: "sourceLabel"
                    textFormat: Text.PlainText
                    text: row.source.label

                    font {
                        family: Kirigami.Theme.fixedWidthFont.family
                        bold: true
                    }
                }

                Tag {
                    objectName: "sourceState"
                    visible: row.newest.length > 0
                    text: row.outdated ? qsTr("update available") : qsTr("up to date")
                    tone: row.outdated ? "warning" : "positive"
                }

                Tag {
                    visible: row.source.fixed
                    text: qsTr("fixed revision")
                }
            }

            LinkLabel {
                Layout.fillWidth: true
                opacity: 0.75
                wrapMode: Text.Wrap
                url: row.source.url
                text: Sources.revision(row.source)

                onLinkActivated: link => row.linkOpened(link)
            }

            Repeater {
                model: row.source.packages

                delegate: Controls.Label {
                    id: entry

                    required property var modelData

                    objectName: "sourcePackage"
                    Layout.fillWidth: true
                    textFormat: Text.PlainText
                    wrapMode: Text.Wrap
                    text: entry.modelData.note.length > 0 ? Helpers.fill(qsTr("%1: %2"), entry.modelData.name, entry.modelData.note) : entry.modelData.name
                }
            }

            Repeater {
                model: row.source.modules

                delegate: Controls.Label {
                    id: module

                    required property string modelData

                    objectName: "sourceModule"
                    Layout.fillWidth: true
                    textFormat: Text.PlainText
                    wrapMode: Text.WrapAnywhere
                    text: module.modelData
                }
            }
        }

        LabelButton {
            objectName: "updateSource"
            visible: !row.source.fixed
            text: qsTr("Update")
            icon.name: "system-upgrade"
            highlighted: row.outdated
            enabled: !row.busy

            onClicked: row.updateRequested()
        }

        LabelButton {
            objectName: "removeSource"
            text: qsTr("Remove")
            icon.name: "list-remove"
            enabled: !row.busy

            onClicked: row.removeRequested()
        }
    }
}
