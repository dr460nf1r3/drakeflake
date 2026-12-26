pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

ColumnLayout {
    id: list

    required property var model

    signal unpersist(string option, string entry)
    signal keep(string option, string entry)

    spacing: Kirigami.Units.smallSpacing

    Kirigami.Heading {
        level: 3
        text: qsTr("Persisted (%1)").arg(card.count)
    }

    Controls.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        opacity: 0.75
        font: Kirigami.Theme.smallFont
        text: list.model.scope === "home" ? qsTr("Folders and files of this user that survive a reboot.") : qsTr("Folders and files of the system that survive a reboot.")
    }

    ListCard {
        id: card

        Layout.fillWidth: true
        Layout.fillHeight: true
        listName: "persistedList"
        model: list.model.persisted
        hint: qsTr("Nothing is persisted")
        hintExplanation: qsTr("Everything on the root file system is removed on reboot.")

        delegate: Controls.ItemDelegate {
            id: row

            required property var modelData

            width: ListView.view.width
            hoverEnabled: true
            Accessible.name: row.modelData.path

            background: SelectionBackground {
                hovered: row.hovered
                focused: row.activeFocus
            }
            contentItem: RowLayout {
                spacing: Kirigami.Units.smallSpacing

                KindIcon {
                    kind: row.modelData.kind
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0

                    Controls.Label {
                        Layout.fillWidth: true
                        elide: Text.ElideMiddle
                        textFormat: Text.PlainText
                        font.strikeout: row.modelData.state === "remove"
                        text: row.modelData.path
                    }

                    Controls.Label {
                        objectName: "persistedOrigin"
                        Layout.fillWidth: true
                        wrapMode: Text.Wrap
                        opacity: 0.75
                        font: Kirigami.Theme.smallFont
                        textFormat: Text.PlainText
                        text: {
                            if (row.modelData.locked)
                                return row.modelData.source.length > 0 ? Helpers.fill(qsTr("in %1, set in %2. Only a change of that file removes it."), row.modelData.storage, row.modelData.source) : qsTr("in %1, set in your own files. Only a change there removes it.").arg(row.modelData.storage);

                            return qsTr("in %1, set by DrakeFlake").arg(row.modelData.storage);
                        }
                    }
                }

                Tag {
                    visible: row.modelData.state !== ""
                    tone: "warning"
                    text: row.modelData.state === "add" ? qsTr("staged") : qsTr("staged removal")
                }

                RowButton {
                    objectName: "unpersist"
                    visible: row.modelData.state !== "remove"
                    enabled: !row.modelData.locked
                    icon.name: "list-remove"
                    text: qsTr("Do Not Keep")
                    hint: qsTr("Removed from the root file system on the next reboot")

                    onClicked: list.unpersist(row.modelData.option, row.modelData.entry)
                }

                RowButton {
                    objectName: "keep"
                    visible: row.modelData.state === "remove"
                    icon.name: "edit-undo"
                    text: qsTr("Keep It")

                    onClicked: list.keep(row.modelData.option, row.modelData.entry)
                }
            }
        }
    }
}
