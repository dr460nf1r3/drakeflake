pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "origins.js" as Origins

ColumnLayout {
    id: details

    required property string path
    required property var reasons

    signal optionRequested(string name)
    signal copyRequested

    spacing: Kirigami.Units.smallSpacing

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        Controls.Label {
            Layout.fillWidth: true
            textFormat: Text.PlainText
            text: details.path
            elide: Text.ElideMiddle
            opacity: 0.7

            font {
                family: Kirigami.Theme.fixedWidthFont.family
                pointSize: Kirigami.Theme.smallFont.pointSize
            }
        }

        IconButton {
            objectName: "copyPath"
            text: qsTr("Copy path")
            icon.name: "edit-copy"

            onClicked: details.copyRequested()
        }
    }

    Controls.Label {
        objectName: "isRoot"
        Layout.fillWidth: true
        visible: details.reasons.chains.length === 0
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        text: qsTr("Nothing else needs it. It is the running system or a profile of your user.")
    }

    Repeater {
        model: details.reasons.chains

        delegate: ColumnLayout {
            id: reason

            required property var modelData

            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.smallSpacing
            spacing: 0

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Controls.Label {
                    objectName: "originText"
                    Layout.fillWidth: true
                    textFormat: Text.PlainText
                    wrapMode: Text.Wrap
                    text: Origins.text(reason.modelData)
                }

                IconButton {
                    objectName: "originOption"
                    visible: reason.modelData.option.length > 0
                    text: qsTr("Show %1").arg(reason.modelData.option)
                    icon.name: "document-edit"

                    onClicked: details.optionRequested(reason.modelData.option)
                }
            }

            Controls.Label {
                objectName: "chainText"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                opacity: 0.8
                text: reason.modelData.chain.slice(1).join(" › ")

                font {
                    family: Kirigami.Theme.fixedWidthFont.family
                    pointSize: Kirigami.Theme.smallFont.pointSize
                }
            }
        }
    }

    Controls.Label {
        objectName: "moreReasons"
        Layout.fillWidth: true
        visible: details.reasons.more > 0
        textFormat: Text.PlainText
        opacity: 0.7
        text: qsTr("%n more need it directly.", "", details.reasons.more)
    }
}
