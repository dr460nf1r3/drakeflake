pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Controls.ItemDelegate {
    id: row

    required property var modelData
    required property bool open
    required property var reasons
    required property bool removable

    signal optionRequested(string name)
    signal copyRequested
    signal removeRequested
    signal dependenciesRequested

    width: ListView.view ? ListView.view.width : implicitWidth
    Accessible.name: row.modelData.name + " " + row.modelData.version
    Accessible.description: row.open ? qsTr("Expanded") : qsTr("Collapsed")

    background: SelectionBackground {
        selected: row.open
        hovered: row.hovered
        focused: row.activeFocus
    }
    contentItem: ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Kirigami.Icon {
                source: row.open ? "go-down" : "go-next"
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Kirigami.Units.iconSizes.small
                opacity: 0.6
            }

            Flow {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Controls.Label {
                    objectName: "installedName"
                    width: Math.min(implicitWidth, parent.width)
                    textFormat: Text.PlainText
                    text: row.modelData.name
                    elide: Text.ElideRight
                    font.family: Kirigami.Theme.fixedWidthFont.family
                    font.bold: true
                }

                Controls.Label {
                    objectName: "installedVersion"
                    width: Math.min(implicitWidth, parent.width)
                    visible: text.length > 0
                    textFormat: Text.PlainText
                    text: row.modelData.version
                    elide: Text.ElideRight
                    opacity: 0.75
                }

                Tag {
                    visible: row.modelData.output.length > 0
                    text: row.modelData.output
                }

                Tag {
                    objectName: "severalTag"
                    visible: row.modelData.several
                    text: qsTr("several versions")
                    tone: "warning"
                }
            }

            Controls.Label {
                visible: row.modelData.freed !== row.modelData.size
                textFormat: Text.PlainText
                text: qsTr("%1 itself").arg(Helpers.size(row.modelData.size))
                font: Kirigami.Theme.smallFont
                opacity: 0.75
            }

            Controls.Label {
                objectName: "installedFreed"
                textFormat: Text.PlainText
                text: qsTr("frees %1").arg(Helpers.size(row.modelData.freed))
            }
        }

        Loader {
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.iconSizes.small + Kirigami.Units.largeSpacing
            Layout.bottomMargin: Kirigami.Units.smallSpacing
            active: row.reasons !== null
            visible: active

            sourceComponent: InstalledReasons {
                path: row.modelData.path
                reasons: row.reasons
                removable: row.removable

                onOptionRequested: name => row.optionRequested(name)
                onCopyRequested: row.copyRequested()
                onRemoveRequested: row.removeRequested()
                onDependenciesRequested: row.dependenciesRequested()
            }
        }
    }
}
