pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

// Asks whether the new system stays. The root helper goes back by itself, so this only shows the time.
Item {
    id: timer

    required property var system
    property real until: timer.system.guard_until
    property int remaining: 0
    readonly property alias dialog: question

    function count(): void {
        timer.remaining = Math.max(0, Math.ceil(timer.until - Date.now() / 1000));
    }

    function answer(keep: bool): void {
        question.close();
        timer.system.answer_guard(keep);
    }

    objectName: "safetyTimer"
    visible: false

    onUntilChanged: {
        timer.count();
        if (timer.until > 0)
            question.open();
        else
            question.close();
    }

    Timer {
        interval: 250
        repeat: true
        running: question.visible

        onTriggered: timer.count()
    }

    Kirigami.PromptDialog {
        id: question

        title: qsTr("Keep the new system?")
        subtitle: timer.remaining > 0 ? qsTr("It runs now. Check that everything you need still works, for example the network. Without an answer, the previous system comes back in %1.").arg(timer.remaining === 1 ? qsTr("1 second") : qsTr("%1 seconds").arg(timer.remaining)) : qsTr("Going back to the previous system…")
        standardButtons: Kirigami.Dialog.NoButton
        showCloseButton: false
        closePolicy: Kirigami.PromptDialog.NoAutoClose

        customFooterActions: [
            Kirigami.Action {
                text: qsTr("Keep")
                icon.name: "dialog-ok-apply"
                enabled: timer.remaining > 0

                onTriggered: timer.answer(true)
            },
            Kirigami.Action {
                text: qsTr("Go Back Now")
                icon.name: "edit-undo"
                enabled: timer.remaining > 0

                onTriggered: timer.answer(false)
            }
        ]
    }
}
