pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "operations.js" as Operations

Item {
    id: guard

    required property var app
    property bool quitting: false
    property bool confirmed: false
    property bool busy: guard.app.systemModel.running
    readonly property var operation: Operations.describe(guard.app.systemModel.operation)
    readonly property alias dialog: quitDialog

    function intercept(close: var): void {
        if (guard.confirmed || !guard.busy)
            return;
        close.accepted = false;
        if (!guard.quitting)
            quitDialog.open();
    }

    function keepRunning(): void {
        quitDialog.close();
    }

    function quit(): void {
        quitDialog.close();
        if (!guard.busy) {
            guard.finish();
            return;
        }
        guard.quitting = true;
        guard.app.systemModel.cancel();

        // Longer than the cancel escalation (Ctrl-C, SIGTERM, SIGKILL), so a stubborn tool is stopped before the app goes.
        giveUp.restart();
    }

    function finish(): void {
        giveUp.stop();
        guard.confirmed = true;
        guard.app.close();
    }

    Connections {
        function onState_changed(): void {
            if (guard.quitting && !guard.busy)
                guard.finish();
        }

        target: guard.app.systemModel
    }

    Timer {
        id: giveUp

        interval: 9000

        onTriggered: guard.finish()
    }

    Kirigami.PromptDialog {
        id: quitDialog

        title: guard.operation.quit
        subtitle: guard.operation.effect
        standardButtons: Kirigami.Dialog.NoButton

        customFooterActions: [
            Kirigami.Action {
                text: qsTr("Stop and Quit")
                icon.name: "process-stop"

                onTriggered: guard.quit()
            },
            Kirigami.Action {
                text: qsTr("Keep Running")
                icon.name: "go-previous"

                onTriggered: guard.keepRunning()
            }
        ]
    }
}
