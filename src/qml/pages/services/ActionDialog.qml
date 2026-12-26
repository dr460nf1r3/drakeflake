import QtQuick
import org.kde.kirigami as Kirigami

import "states.js" as States

Kirigami.PromptDialog {
    id: dialog

    property string action: ""
    property var unit: ({})

    signal confirmed(string action)

    function ask(action: string, unit: var): void {
        dialog.action = action;
        dialog.unit = unit;
        dialog.open();
    }

    title: dialog.action === "stop" ? qsTr("Stop %1?").arg(dialog.unit.unit) : qsTr("Restart %1?").arg(dialog.unit.unit)
    subtitle: States.warning(dialog.action, dialog.unit)
    standardButtons: Kirigami.Dialog.Cancel

    customFooterActions: [
        Kirigami.Action {
            text: dialog.action === "stop" ? qsTr("Stop") : qsTr("Restart")
            icon.name: States.actionIcon(dialog.action)

            onTriggered: {
                dialog.close();
                dialog.confirmed(dialog.action);
            }
        }
    ]
}
