pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Controls.Control {
    id: row

    required property var modelData
    property bool idle: true
    readonly property bool editable: row.modelData.refusal === null

    signal openRequested
    signal addRequested
    signal removeRequested(string attr)

    objectName: "shellRow"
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
    contentItem: ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Controls.Label {
                objectName: "shellName"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                elide: Text.ElideRight
                font.bold: true
                text: row.modelData.name
            }

            Tag {
                objectName: "shellHook"
                visible: row.modelData.hook
                text: qsTr("runs commands at the start")
            }

            LabelButton {
                objectName: "addShellPackage"
                visible: row.editable
                enabled: row.idle
                text: qsTr("Add Package…")
                icon.name: "list-add"

                onClicked: row.addRequested()
            }

            LabelButton {
                objectName: "openShell"
                enabled: row.modelData.openable && row.modelData.error === null
                text: qsTr("Open Terminal")
                icon.name: "dialog-scripts"

                onClicked: row.openRequested()
            }
        }

        ErrorMessage {
            objectName: "shellRowError"
            Layout.fillWidth: true
            problem: row.modelData.error ?? ""
        }

        Controls.Label {
            objectName: "shellNotOpenable"
            Layout.fillWidth: true
            visible: !row.modelData.openable
            wrapMode: Text.Wrap
            text: qsTr("Nix has no way to open a shell with this name.")
        }

        Controls.Label {
            objectName: "shellPackages"
            Layout.fillWidth: true
            visible: row.modelData.error === null
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: row.modelData.packages.length > 0 ? row.modelData.packages.map(entry => (entry.name + " " + entry.version).trim()).join(", ") : qsTr("No packages")
        }

        PackageChips {
            objectName: "listedPackages"
            Layout.fillWidth: true
            visible: row.modelData.listed.length > 0
            packages: row.modelData.listed
            enabled: row.idle

            onRemoveRequested: attr => row.removeRequested(attr)
        }

        Controls.Label {
            objectName: "shellRefusal"
            Layout.fillWidth: true
            visible: !row.editable
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            textFormat: Text.PlainText
            text: Helpers.fill(qsTr("Change the packages of this shell in its file. %1"), row.modelData.refusal ?? "")
        }
    }
}
