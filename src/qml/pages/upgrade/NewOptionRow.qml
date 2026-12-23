pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

Controls.Control {
    id: row

    required property var modelData
    required property bool known

    signal optionRequested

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
    contentItem: ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Controls.Label {
                objectName: "newOptionName"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                text: row.modelData.option
                wrapMode: Text.WrapAnywhere
                font.family: Kirigami.Theme.fixedWidthFont.family
                font.bold: true
            }

            Controls.Label {
                Layout.alignment: Qt.AlignTop
                Layout.maximumWidth: row.availableWidth / 3
                visible: text.length > 0
                opacity: 0.75
                elide: Text.ElideRight
                textFormat: Text.PlainText
                text: row.modelData.type
            }
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: text.length > 0
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: row.modelData.summary
        }

        Controls.Label {
            objectName: "newOptionReason"
            Layout.fillWidth: true
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: {
                const by = row.modelData.by;
                const reason = row.modelData.reason === "installed" ? qsTr("You have %1 installed").arg(by) : row.modelData.reason === "related" ? qsTr("Related to %1").arg(by) : qsTr("You use %1").arg(by);
                return row.modelData.more > 0 ? qsTr("%1 · more options in this module: %2").arg(reason).arg(row.modelData.more) : reason;
            }
        }

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            LabelButton {
                objectName: "newOptionShow"
                visible: row.known
                text: qsTr("Show the Option")
                icon.name: "view-list-details"

                onClicked: row.optionRequested()
            }

            LabelButton {
                objectName: "newOptionCopy"
                text: qsTr("Copy the Name")
                icon.name: "edit-copy"

                onClicked: clipboard.copyText(row.modelData.option)
            }
        }

        Clipboard {
            id: clipboard
        }
    }
}
