pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

// Opened for a secret it asks for the option, and opened for an option it asks for the secret.
Kirigami.Dialog {
    id: sheet

    required property var app
    property bool forOption: false
    property string secret: ""
    property var option: null
    property var choices: []
    property string problem: ""
    readonly property var secrets: sheet.app.secretsModel
    readonly property bool known: sheet.secrets.host.known
    readonly property var usable: {
        void sheet.app.changeModel.revision;
        void sheet.secrets.host;
        return sheet.visible ? sheet.secrets.usable() : [];
    }
    readonly property bool password: sheet.option !== null && sheet.option.name.endsWith(".hashedPasswordFile")
    readonly property bool complete: sheet.secret.length > 0 && sheet.option !== null

    signal staged

    function showSecret(name: string): void {
        const passwords = sheet.secrets.host.passwords.map(option => ({
                    name: option,
                    type: "null or string"
                }));
        sheet.choices = passwords.concat(sheet.app.optionModel.file_options());
        sheet.begin(false, name, null);
    }

    function showOption(option: var): void {
        sheet.begin(true, "", option);

        if (!sheet.known && !sheet.secrets.reading)
            sheet.secrets.load();
    }

    function begin(forOption: bool, secret: string, option: var): void {
        sheet.forOption = forOption;
        sheet.secret = secret;
        sheet.option = option;
        sheet.problem = "";
        sheet.open();
    }

    function submit(): void {
        sheet.problem = sheet.secrets.use_secret(sheet.secret, sheet.option.name, sheet.option.type);

        if (sheet.problem.length > 0)
            return;

        sheet.staged();
        sheet.close();
    }

    objectName: "useSecretSheet"
    title: sheet.forOption ? qsTr("Use a Secret") : qsTr("Use %1").arg(sheet.secret)
    preferredWidth: Kirigami.Units.gridUnit * 30
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    customFooterActions: [
        Kirigami.Action {
            text: qsTr("Stage")
            icon.name: "list-add"
            enabled: sheet.complete

            onTriggered: sheet.submit()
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
            Layout.preferredWidth: Kirigami.Units.gridUnit * 30
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: sheet.forOption ? qsTr("%1 gets the path of the secret.").arg(sheet.option?.name ?? "") : qsTr("The option gets the path of the secret.")
        }

        LoadingMessage {
            objectName: "useReading"
            Layout.fillWidth: true
            visible: !sheet.known && sheet.secrets.reading
            text: qsTr("Reading the secrets of this host…")
        }

        FilterPicker {
            objectName: "usePicker"
            Layout.fillWidth: true
            visible: sheet.forOption ? sheet.usable.length > 0 : sheet.choices.length > 0
            purpose: sheet.forOption ? qsTr("Secret") : qsTr("Option")
            displayText: sheet.forOption ? sheet.secret || qsTr("Choose a Secret…") : sheet.option?.name ?? qsTr("Choose an Option…")
            options: (sheet.forOption ? sheet.usable : sheet.choices.map(option => option.name)).map(name => ({
                        value: name,
                        label: name
                    }))
            currentValue: sheet.forOption ? sheet.secret : sheet.option?.name ?? ""

            onPicked: value => {
                sheet.problem = "";

                if (sheet.forOption)
                    sheet.secret = value;
                else
                    sheet.option = sheet.choices.find(option => option.name === value);
            }
        }

        Kirigami.InlineMessage {
            objectName: "useNothing"
            Layout.fillWidth: true
            visible: sheet.forOption ? !sheet.secrets.reading && sheet.usable.length === 0 : sheet.choices.length === 0
            type: Kirigami.MessageType.Information
            text: {
                if (!sheet.forOption)
                    return qsTr("No option of this host takes a file with a secret.");

                const error = sheet.secrets.declared_error;
                return error.length > 0 ? Helpers.richText(error) : qsTr("The system has no secret. Declare one on the Secrets page first.");
            }
        }

        Kirigami.InlineMessage {
            objectName: "usePassword"
            Layout.fillWidth: true
            visible: sheet.password
            type: Kirigami.MessageType.Warning
            text: qsTr("The secret must hold a hash from mkpasswd, not the password. DrakeFlake does not decrypt it and cannot check this. With another value the user cannot log in with a password.")
        }

        Controls.Label {
            objectName: "useOwner"
            Layout.fillWidth: true
            visible: sheet.option !== null && !sheet.password
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: qsTr("The service must be able to read the secret. If it does not run as root, set its user as the owner.")
        }

        ErrorMessage {
            Layout.fillWidth: true
            problem: sheet.problem
        }
    }
}
