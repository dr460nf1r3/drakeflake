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
    required property bool removable

    signal optionRequested(string name)
    signal copyRequested
    signal removeRequested
    signal dependenciesRequested

    spacing: Kirigami.Units.smallSpacing

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        Controls.Label {
            Layout.fillWidth: true
            Layout.maximumWidth: Math.ceil(implicitWidth)
            textFormat: Text.PlainText
            text: details.path
            elide: Text.ElideMiddle
            opacity: 0.75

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

        Item {
            Layout.fillWidth: true
        }
    }

    LabelButton {
        objectName: "removeFromMyFile"
        visible: details.removable
        text: qsTr("Remove from My File…")
        icon.name: "list-remove"

        onClicked: details.removeRequested()
    }

    LabelButton {
        objectName: "showDependencies"
        text: qsTr("Show Dependencies")
        icon.name: "view-list-tree"

        onClicked: details.dependenciesRequested()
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
                spacing: Kirigami.Units.largeSpacing

                Controls.Label {
                    objectName: "originText"
                    Layout.fillWidth: true
                    Layout.maximumWidth: Math.ceil(implicitWidth)
                    textFormat: Text.PlainText
                    wrapMode: Text.Wrap
                    text: Origins.text(reason.modelData)
                }

                IconButton {
                    objectName: "originOption"
                    visible: reason.modelData.option.length > 0
                    text: qsTr("Show %1").arg(reason.modelData.option)
                    icon.name: "view-list-details"

                    onClicked: details.optionRequested(reason.modelData.option)
                }

                Item {
                    Layout.fillWidth: true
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
        opacity: 0.75
        text: qsTr("And %1 more.").arg(details.reasons.more)
    }
}
