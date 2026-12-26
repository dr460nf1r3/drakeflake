pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: list

    required property var model
    readonly property var total: list.model.ephemeral_total
    readonly property var rows: list.model.ephemeral

    signal scanRequested
    signal persist(string path, string kind)

    function withHidden(text: string, hidden: int): string {
        if (hidden === 0)
            return text;

        return hidden === 1 ? qsTr("%1, 1 entry not listed").arg(text) : qsTr("%1, %2 entries not listed").arg(text).arg(hidden);
    }

    spacing: Kirigami.Units.smallSpacing

    onRowsChanged: card.show(list.rows)

    Kirigami.Heading {
        level: 3
        text: qsTr("Removed on Reboot")
    }

    Controls.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        opacity: 0.75
        font: Kirigami.Theme.smallFont
        textFormat: Text.PlainText
        text: {
            if (list.model.scanning)
                return qsTr("Scanning the root file system…");
            if (!list.model.scanned)
                return qsTr("Not scanned yet.");

            const fileSystem = list.model.file_system;
            const where = list.model.compared ? qsTr("%1, compared with the blank snapshot").arg(fileSystem) : fileSystem;
            const size = Qt.locale().formattedDataSize(list.total.size);

            const all = list.total.files === 1 ? qsTr("%1 in 1 file (%2)").arg(size).arg(where) : qsTr("%1 in %2 files (%3)").arg(size).arg(list.total.files.toLocaleString(Qt.locale(), "f", 0)).arg(where);

            return list.withHidden(all, list.total.hidden);
        }
    }

    ListCard {
        id: card

        Layout.fillWidth: true
        Layout.fillHeight: true
        listName: "ephemeralList"
        hintShown: card.count === 0 && !list.model.scanning && list.total.files === 0
        hint: list.model.scanned ? qsTr("Nothing is removed on reboot") : qsTr("Scan to see what a reboot removes")
        hintExplanation: list.model.scanned ? "" : qsTr("It needs the administrator password to read every folder.")

        hintAction: Kirigami.Action {
            enabled: !list.model.scanned
            text: qsTr("Scan Root File System")
            icon.name: "search"

            onTriggered: list.scanRequested()
        }
        delegate: Controls.ItemDelegate {
            id: row

            required property var modelData

            width: ListView.view.width
            hoverEnabled: true
            leftPadding: Kirigami.Units.largeSpacing + row.modelData.depth * Kirigami.Units.gridUnit
            Accessible.name: row.modelData.name

            background: SelectionBackground {
                hovered: row.hovered
                focused: row.activeFocus
            }
            contentItem: RowLayout {
                spacing: Kirigami.Units.smallSpacing

                Kirigami.Icon {
                    source: row.modelData.expandable ? (row.modelData.expanded ? "go-down" : "go-next") : ""
                    Layout.preferredWidth: Kirigami.Units.iconSizes.small
                    Layout.preferredHeight: Kirigami.Units.iconSizes.small
                }

                KindIcon {
                    kind: row.modelData.kind
                }

                Controls.Label {
                    Layout.fillWidth: true
                    elide: Text.ElideMiddle
                    textFormat: Text.PlainText
                    text: row.modelData.name
                }

                Controls.Label {
                    objectName: "ephemeralSize"
                    opacity: 0.75
                    font: Kirigami.Theme.smallFont
                    textFormat: Text.PlainText
                    text: {
                        if (row.modelData.denied)
                            return qsTr("not readable");

                        const size = Qt.locale().formattedDataSize(row.modelData.size);

                        if (row.modelData.kind !== "dir")
                            return size;

                        const files = row.modelData.files === 1 ? qsTr("%1, 1 file").arg(size) : qsTr("%1, %2 files").arg(size).arg(row.modelData.files);

                        return list.withHidden(files, row.modelData.hidden);
                    }
                }

                RowButton {
                    objectName: "persist"
                    icon.name: "list-add"
                    text: qsTr("Keep")
                    hint: row.modelData.kind === "dir" ? qsTr("Keep this folder across reboots") : qsTr("Keep this file across reboots")

                    onClicked: list.persist(row.modelData.path, row.modelData.kind)
                }
            }

            onClicked: {
                if (row.modelData.expandable)
                    list.model.toggle(row.modelData.path);
            }
        }
    }
}
