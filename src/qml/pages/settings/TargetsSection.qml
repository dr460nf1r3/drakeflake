pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

SettingsSection {
    id: section

    required property var targets
    required property var setupModel
    required property string defaultFlake
    // DRAKEFLAKE_FLAKE can load another flake than the selected target.
    required property string loadedFlake
    required property string loadedHost
    readonly property real labelWidth: savedLabel.implicitWidth
    readonly property alias sheet: targetSheet
    readonly property alias removeDialog: removeDialog
    property string error: ""
    property string removing: ""

    signal switchRequested(string name)

    function isLoaded(target: var): bool {
        return target.active && target.flake === section.loadedFlake && (target.host === "" || target.host === section.loadedHost);
    }

    SectionHeading {
        Layout.columnSpan: section.columns
        text: qsTr("Targets")
    }

    FieldLabel {
        id: savedLabel

        Layout.alignment: Qt.AlignTop
        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Saved flakes:")
    }

    ColumnLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        Repeater {
            id: savedTargets

            model: section.targets.targets

            delegate: TargetRow {
                id: targetRow

                objectName: "targetRow"
                Layout.fillWidth: true
                count: savedTargets.count
                loaded: section.isLoaded(targetRow.modelData)

                onOpenRequested: section.switchRequested(targetRow.modelData.name)
                onEditRequested: targetSheet.showTarget(targetRow.modelData)
                onRemoveRequested: {
                    section.removing = targetRow.modelData.name;
                    removeDialog.open();
                }
                onMoveRequested: up => section.error = up ? section.targets.move_up(targetRow.modelData.name) : section.targets.move_down(targetRow.modelData.name)
                onTrayToggled: enabled => section.error = section.targets.set_tray(targetRow.modelData.name, enabled)
            }
        }

        LabelButton {
            objectName: "targetAdd"
            text: qsTr("Add Target…")
            icon.name: "list-add"

            onClicked: targetSheet.showNew()
        }

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: qsTr("A target is a flake with a host. One is loaded at a time. The tray checks every target that is marked for it.")
        }

        ErrorMessage {
            objectName: "targetsError"
            Layout.fillWidth: true
            problem: section.error
        }
    }

    TargetSheet {
        id: targetSheet

        targets: section.targets
        setupModel: section.setupModel
        defaultFlake: section.defaultFlake
    }

    Kirigami.PromptDialog {
        id: removeDialog

        title: qsTr("Remove %1?").arg(section.removing)
        subtitle: qsTr("DrakeFlake forgets the target and its cache. The flake itself stays as it is.")
        standardButtons: Kirigami.Dialog.NoButton

        customFooterActions: [
            Kirigami.Action {
                objectName: "targetRemoveConfirm"
                text: qsTr("Remove")
                icon.name: "edit-delete"

                onTriggered: {
                    section.error = section.targets.remove(section.removing);
                    removeDialog.close();
                }
            },
            Kirigami.Action {
                text: qsTr("Cancel")
                icon.name: "dialog-cancel"

                onTriggered: removeDialog.close()
            }
        ]
    }
}
