pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

Controls.ItemDelegate {
    id: row

    required property var modelData
    required property bool open
    required property bool picked
    required property bool hasRules
    required property bool canDeclare
    required property bool wholeSystem

    signal pickRequested(bool on)
    signal declareRequested(var keys)
    signal useRequested(string name)
    signal removeRequested(string user, string name)
    signal editRequested
    signal updateKeysRequested
    signal trackRequested

    width: ListView.view ? ListView.view.width : implicitWidth
    Accessible.name: row.modelData.name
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

            CheckBox {
                objectName: "pickFile"
                checked: row.picked
                Accessible.name: qsTr("Select %1").arg(row.modelData.name)

                onToggled: row.pickRequested(checked)
            }

            Kirigami.Icon {
                source: row.open ? "go-down" : "go-next"
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Kirigami.Units.iconSizes.small
                opacity: 0.6
            }

            Controls.Label {
                id: nameLabel

                objectName: "secretFileName"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                text: row.modelData.name
                elide: Text.ElideMiddle
                font.family: Kirigami.Theme.fixedWidthFont.family
                font.bold: true
            }

            Tag {
                objectName: "missingTag"
                visible: row.modelData.missing > 0
                text: row.modelData.missing === 1 ? qsTr("1 key missing") : qsTr("%1 keys missing").arg(row.modelData.missing)
                tone: "negative"
            }

            Tag {
                objectName: "untrackedTag"
                visible: row.modelData.untracked
                text: qsTr("not in git")
                tone: "warning"
            }

            Tag {
                objectName: "stagedTag"
                visible: row.modelData.secrets.some(secret => secret.staged)
                text: qsTr("not applied")
                tone: "warning"
            }

            Controls.Label {
                textFormat: Text.PlainText
                text: {
                    if (row.modelData.format === "binary")
                        return qsTr("binary");

                    return row.modelData.keys.length === 1 ? qsTr("1 key") : qsTr("%1 keys").arg(row.modelData.keys.length);
                }
                opacity: 0.75
            }

            LabelButton {
                objectName: "editFile"
                text: qsTr("Edit")
                icon.name: "document-edit"
                Accessible.name: qsTr("Edit %1").arg(row.modelData.name)

                onClicked: row.editRequested()
            }
        }

        Loader {
            Layout.fillWidth: true
            Layout.leftMargin: nameLabel.x
            Layout.bottomMargin: Kirigami.Units.smallSpacing
            active: row.open
            visible: active

            sourceComponent: SecretFileDetails {
                file: row.modelData
                hasRules: row.hasRules
                canDeclare: row.canDeclare
                wholeSystem: row.wholeSystem

                onDeclareRequested: keys => row.declareRequested(keys)
                onUseRequested: name => row.useRequested(name)
                onRemoveRequested: (user, name) => row.removeRequested(user, name)
                onUpdateKeysRequested: row.updateKeysRequested()
                onTrackRequested: row.trackRequested()
            }
        }
    }
}
