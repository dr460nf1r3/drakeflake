pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Kirigami.Dialog {
    id: sheet

    property var generation: ({})
    // "switch", "test" or "boot".
    property string action: "switch"
    property bool busy: false
    property bool wholeSystem: true

    signal chosen(int id, string action)

    function show(generation: var, action: string): void {
        sheet.generation = generation;
        sheet.action = action;
        sheet.open();
    }

    function choose(action: string): void {
        sheet.close();
        sheet.chosen(sheet.generation.id, action);
    }

    objectName: "switchSheet"
    title: (sheet.action === "test" ? qsTr("Test Generation %1?") : sheet.action === "boot" ? qsTr("Boot Generation %1?") : qsTr("Switch to Generation %1?")).arg(sheet.generation.id || "")
    preferredWidth: Kirigami.Units.gridUnit * 28
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    // No button is the default, so Enter never switches.
    customFooterActions: [
        Kirigami.Action {
            objectName: "switchConfirm"
            text: sheet.action === "test" ? qsTr("Test") : sheet.action === "boot" ? qsTr("Boot Next Time") : qsTr("Switch")
            icon.name: sheet.action === "test" ? "media-playback-start" : sheet.action === "boot" ? "system-reboot" : "system-switch-user"
            enabled: !sheet.busy

            onTriggered: sheet.choose(sheet.action)
        },
        Kirigami.Action {
            objectName: "switchCompare"
            text: qsTr("Compare")
            icon.name: "vcs-diff"
            enabled: !sheet.busy

            onTriggered: sheet.choose("compare")
        },
        Kirigami.Action {
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: sheet.close()
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Controls.Label {
            Layout.fillWidth: true
            Layout.preferredWidth: Kirigami.Units.gridUnit * 28
            wrapMode: Text.Wrap
            text: {
                if (!sheet.wholeSystem)
                    return qsTr("The files, packages and services of your home become the ones of this generation. To go back, switch to the generation that is in use now.");
                if (sheet.action === "test")
                    return qsTr("The generation becomes the running system now, until the next reboot. Services that differ restart. The default at boot stays as it is.");
                if (sheet.action === "boot")
                    return qsTr("The generation becomes the default at boot. The running system stays as it is until you restart the computer.");
                return qsTr("The generation becomes the running system now and the default at boot. Services that differ restart. To go back, switch to the generation that runs now.");
            }
        }

        GridLayout {
            columns: 2
            columnSpacing: Kirigami.Units.largeSpacing
            rowSpacing: Kirigami.Units.smallSpacing

            FieldLabel {
                text: qsTr("Created:")
            }

            Controls.Label {
                Layout.fillWidth: true
                textFormat: Text.PlainText
                text: Helpers.formatDate(sheet.generation.date)
            }

            FieldLabel {
                visible: version.visible
                text: qsTr("Version:")
            }

            Controls.Label {
                id: version

                Layout.fillWidth: true
                visible: version.text.length > 0
                textFormat: Text.PlainText
                wrapMode: Text.WrapAnywhere
                text: sheet.generation.version || ""
            }

            FieldLabel {
                visible: kernel.visible
                text: qsTr("Kernel:")
            }

            Controls.Label {
                id: kernel

                objectName: "switchKernel"
                Layout.fillWidth: true
                visible: kernel.text.length > 0
                textFormat: Text.PlainText
                text: sheet.generation.kernel || ""
            }
        }
    }
}
