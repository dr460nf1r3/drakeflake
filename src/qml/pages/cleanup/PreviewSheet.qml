pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "keepers.js" as Keepers

Kirigami.Dialog {
    id: sheet

    required property var preview
    required property bool nh
    required property int keep
    property bool reading: false
    property bool busy: false
    readonly property int kept: sheet.preview?.keep ?? 0
    readonly property var parts: sheet.preview?.parts ?? []

    signal confirmed

    objectName: "cleanupPreviewSheet"
    title: qsTr("What This Cleanup Removes")
    preferredWidth: Kirigami.Units.gridUnit * 34
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    // No button is the default, so Enter never deletes anything.
    customFooterActions: [
        Kirigami.Action {
            objectName: "cleanupConfirm"
            text: sheet.nh ? qsTr("Clean Up…") : qsTr("Clean Up")
            icon.name: "edit-clear-all"
            enabled: !sheet.busy && !sheet.reading

            onTriggered: {
                sheet.close();
                sheet.confirmed();
            }
        },
        Kirigami.Action {
            objectName: "cleanupCancel"
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: sheet.close()
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        Controls.Label {
            objectName: "cleanupPreviewSummary"
            Layout.fillWidth: true
            Layout.bottomMargin: Kirigami.Units.smallSpacing
            wrapMode: Text.Wrap
            font.bold: true
            text: {
                if (sheet.preview)
                    return Keepers.summary(sheet.preview, Helpers.size(sheet.preview.freed));
                return sheet.reading ? qsTr("Reading the store…") : qsTr("The store could not be read, so what goes is not known.");
            }
        }

        InlineMessage {
            objectName: "cleanupKeepsMore"
            Layout.fillWidth: true
            visible: sheet.kept > Math.max(1, sheet.keep)
            text: qsTr("The newest %1 generations stay, because the running or the booted one is among them. Restart into a newer one to remove more.").arg(sheet.kept)
        }

        Repeater {
            model: sheet.parts

            delegate: Controls.Label {
                required property var modelData

                objectName: "cleanupPreviewLine"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.WrapAtWordBoundaryOrAnywhere
                text: Keepers.previewLine(modelData)
            }
        }

        Controls.Label {
            Layout.fillWidth: true
            Layout.preferredWidth: Kirigami.Units.gridUnit * 34
            Layout.topMargin: Kirigami.Units.smallSpacing
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: sheet.nh ? qsTr("Removed generations cannot be restored. nh lists them again, with the profiles of other users, and asks in the Console before it deletes. A deduplicated store frees less than the sizes say.") : qsTr("Removed generations cannot be restored. Without nh there is no further question. A deduplicated store frees less than the sizes say.")
        }
    }
}
