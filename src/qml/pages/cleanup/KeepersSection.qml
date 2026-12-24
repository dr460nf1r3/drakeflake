pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "keepers.js" as Keepers

ColumnLayout {
    id: section

    required property var generationsModel
    readonly property var keepers: section.generationsModel.keepers || ({})
    readonly property var rows: section.keepers.rows || []
    readonly property alias removeDialog: removeDialog
    readonly property int few: 8
    property bool all: false
    property var removing: ({})

    function act(row: var, action: string): void {
        if (action === "remove") {
            section.removing = row;
            section.removeDialog.open();
        } else {
            section.generationsModel.change_keeper(row.id, action);
        }
    }

    spacing: 0

    SectionHeading {
        Layout.fillWidth: true
        text: qsTr("What Keeps Space in Use")
    }

    Controls.Label {
        Layout.fillWidth: true
        Layout.bottomMargin: Kirigami.Units.smallSpacing
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: qsTr("Nix never deletes what one of these needs. The size is what only that one keeps, so a cleanup without it frees up to that much.")
    }

    ErrorMessage {
        objectName: "keepersError"
        Layout.fillWidth: true
        problem: section.keepers.error || ""
    }

    Controls.Label {
        objectName: "keepersLoading"
        visible: section.generationsModel.keepers_loading && section.rows.length === 0
        text: qsTr("Reading…")
    }

    Repeater {
        id: repeater

        model: section.all ? section.rows : section.rows.slice(0, section.few)

        delegate: KeeperRow {
            id: row

            Layout.fillWidth: true
            busy: section.generationsModel.keepers_loading

            onActionRequested: action => section.act(row.modelData, action)
        }
    }

    LabelButton {
        objectName: "keepersAll"
        Layout.topMargin: Kirigami.Units.largeSpacing
        visible: section.rows.length > section.few
        text: section.all ? qsTr("Show Fewer") : qsTr("Show All (%1)").arg(section.rows.length)
        icon.name: section.all ? "go-up" : "go-down"

        onClicked: section.all = !section.all
    }

    Kirigami.PromptDialog {
        id: removeDialog

        objectName: "keeperRemoveDialog"
        title: qsTr("Remove %1?").arg(section.removing.path ? Keepers.title(section.removing) : "")
        subtitle: section.removing.kind === "shell" ? qsTr("The next cleanup frees up to %1. direnv builds the shell again when you enter the folder. Your files stay.").arg(Helpers.size(section.removing.freed || 0)) : qsTr("Only the link goes, and the next cleanup frees up to %1.").arg(Helpers.size(section.removing.freed || 0))
        standardButtons: Kirigami.Dialog.NoButton

        // No button is the default, so Enter never removes anything.
        customFooterActions: [
            Kirigami.Action {
                objectName: "keeperRemoveConfirm"
                text: qsTr("Remove")
                icon.name: "edit-delete"

                onTriggered: {
                    removeDialog.close();
                    section.generationsModel.change_keeper(section.removing.id, "remove");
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
