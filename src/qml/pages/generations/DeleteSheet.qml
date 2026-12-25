import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../main/helpers.js" as Helpers

Kirigami.Dialog {
    id: sheet

    property var generation: ({})
    property bool busy: false
    property bool wholeSystem: true

    signal confirmed(int id)

    function show(generation: var): void {
        sheet.generation = generation;
        sheet.open();
    }

    objectName: "deleteSheet"
    title: qsTr("Delete Generation %1?").arg(sheet.generation.id || "")
    preferredWidth: Kirigami.Units.gridUnit * 26
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    // No button is the default, so Enter never deletes.
    customFooterActions: [
        Kirigami.Action {
            objectName: "deleteConfirm"
            text: qsTr("Delete")
            icon.name: "edit-delete"
            enabled: !sheet.busy

            onTriggered: {
                sheet.close();
                sheet.confirmed(sheet.generation.id);
            }
        },
        Kirigami.Action {
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: sheet.close()
        }
    ]

    ColumnLayout {
        Controls.Label {
            objectName: "deleteText"
            textFormat: Text.PlainText
            Layout.fillWidth: true
            Layout.preferredWidth: Kirigami.Units.gridUnit * 26
            wrapMode: Text.Wrap
            text: qsTr("Created: %1").arg(Helpers.formatDate(sheet.generation.date)) + "\n\n" + (!sheet.wholeSystem ? qsTr("You can no longer go back to this generation, and this cannot be undone. The next cleanup frees its space.") : qsTr("You can no longer go back to this generation, and this cannot be undone. Its boot menu entry stays until the next rebuild. The next cleanup frees its space."))
        }
    }
}
