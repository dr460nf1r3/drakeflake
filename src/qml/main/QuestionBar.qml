pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import QtQuick.Window
import org.kde.kirigami as Kirigami

import "../components"
import "helpers.js" as Helpers

ColumnLayout {
    id: bar

    required property var consoleModel
    readonly property bool asking: bar.consoleModel.prompt.length > 0
    readonly property bool wantsPassword: bar.asking && bar.consoleModel.prompt_password

    // An empty answer would cost one of the user's password attempts.
    function sendPassword(): void {
        if (passwordField.text.length === 0)
            return;

        bar.consoleModel.answer_password(passwordField.text);
        passwordField.text = "";
    }

    // Someone who types elsewhere keeps the focus, or the rest of the text would land in the password.
    function takeFocus(): void {
        const focused = bar.Window.window ? bar.Window.window.activeFocusItem : null;

        if (!(focused instanceof TextInput || focused instanceof TextEdit))
            passwordField.forceActiveFocus();
    }

    visible: bar.asking
    spacing: 0

    onAskingChanged: {
        if (bar.asking && bar.Window.window)
            bar.Window.window.alert(0);
    }
    onWantsPasswordChanged: {
        passwordField.text = "";

        if (bar.wantsPassword)
            Qt.callLater(bar.takeFocus);
    }

    Kirigami.InlineMessage {
        objectName: "questionMessage"
        Layout.fillWidth: true
        position: Kirigami.InlineMessage.Position.Header
        visible: bar.asking && !bar.wantsPassword
        type: Kirigami.MessageType.Warning
        text: Helpers.richText(bar.consoleModel.prompt_core.length > 0 ? bar.consoleModel.prompt_core : bar.consoleModel.prompt)

        actions: [
            Kirigami.Action {
                text: qsTr("Yes")
                icon.name: "dialog-ok-apply"

                onTriggered: bar.consoleModel.answer_yes()
            },
            Kirigami.Action {
                text: qsTr("No")
                icon.name: "dialog-cancel"

                onTriggered: bar.consoleModel.answer_no()
            }
        ]
    }

    // The password goes to the program and is never shown or logged.
    Controls.Pane {
        Layout.fillWidth: true
        visible: bar.wantsPassword

        contentItem: RowLayout {
            spacing: Kirigami.Units.smallSpacing

            Kirigami.Icon {
                source: "dialog-password"
                Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
            }

            Controls.Label {
                objectName: "passwordPrompt"
                Layout.maximumWidth: bar.width / 2
                text: bar.consoleModel.prompt
                textFormat: Text.PlainText
                elide: Text.ElideRight
            }

            Kirigami.PasswordField {
                id: passwordField

                objectName: "passwordAnswer"
                Layout.fillWidth: true
                Accessible.name: bar.consoleModel.prompt

                onAccepted: bar.sendPassword()
            }

            LabelButton {
                objectName: "sendPassword"
                text: qsTr("Send")
                icon.name: "go-next"
                enabled: passwordField.text.length > 0

                onClicked: bar.sendPassword()
            }
        }
    }
}
