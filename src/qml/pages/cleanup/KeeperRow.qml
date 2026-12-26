pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "keepers.js" as Keepers

// Folder and package names come from the disk, so every label is plain text.
Controls.Control {
    id: row

    required property var modelData
    required property bool busy
    readonly property bool canKeep: row.modelData.kind === "shell" || row.modelData.kind === "result"

    signal actionRequested(string action)

    objectName: "keeperRow"
    padding: Kirigami.Units.smallSpacing
    leftPadding: 0
    rightPadding: 0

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
            spacing: 0

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Controls.Label {
                    objectName: "keeperTitle"
                    Layout.fillWidth: true
                    Layout.maximumWidth: keptTag.visible ? Math.ceil(implicitWidth) : Number.POSITIVE_INFINITY
                    textFormat: Text.PlainText
                    elide: Text.ElideMiddle
                    text: Keepers.title(row.modelData)
                }

                Tag {
                    id: keptTag

                    visible: row.modelData.kept
                    tone: "positive"
                    text: qsTr("kept")
                }
            }

            Controls.Label {
                objectName: "keeperDetail"
                Layout.fillWidth: true
                font: Kirigami.Theme.smallFont
                opacity: 0.75
                textFormat: Text.PlainText
                elide: Text.ElideMiddle
                text: row.modelData.path.length > 0 ? qsTr("%1 · %2").arg(Keepers.kind(row.modelData)).arg(row.modelData.path) : Keepers.kind(row.modelData)
            }
        }

        Controls.Label {
            objectName: "keeperSize"
            Layout.minimumWidth: Kirigami.Units.gridUnit * 4
            horizontalAlignment: Text.AlignRight
            textFormat: Text.PlainText
            opacity: row.modelData.freed > 0 ? 1 : 0.75
            text: row.modelData.freed > 0 ? Helpers.size(row.modelData.freed) : qsTr("shared")
        }

        // The slots stay without their button, so the sizes line up.
        Item {
            implicitWidth: keepButton.implicitWidth
            implicitHeight: keepButton.implicitHeight

            IconButton {
                id: keepButton

                objectName: "keeperKeep"
                visible: row.canKeep || row.modelData.kind === "pin"
                enabled: !row.busy
                text: row.modelData.kept ? qsTr("Let cleanups remove it") : qsTr("Keep in every cleanup")
                icon.name: row.modelData.kept ? "window-unpin" : "window-pin"

                onClicked: row.actionRequested(row.modelData.kept ? "release" : "keep")
            }
        }

        Item {
            implicitWidth: removeButton.implicitWidth
            implicitHeight: removeButton.implicitHeight

            IconButton {
                id: removeButton

                objectName: "keeperRemove"
                visible: row.modelData.removable
                enabled: !row.busy
                text: qsTr("Remove…")
                icon.name: "edit-delete"

                onClicked: row.actionRequested("remove")
            }
        }
    }
}
