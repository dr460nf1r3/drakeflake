pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: details

    required property var file
    required property bool hasRules
    required property bool canDeclare
    required property bool wholeSystem

    signal declareRequested(var keys)
    signal useRequested(string name)
    signal removeRequested(string user, string name)
    signal updateKeysRequested
    signal trackRequested

    spacing: Kirigami.Units.smallSpacing

    Repeater {
        model: details.file.secrets

        delegate: RowLayout {
            id: secret

            required property var modelData

            objectName: "secretUse"
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Controls.Label {
                Layout.maximumWidth: details.width / 2
                textFormat: Text.PlainText
                text: secret.modelData.key.length > 0 ? secret.modelData.key : qsTr("whole file")
                elide: Text.ElideMiddle
                font.family: Kirigami.Theme.fixedWidthFont.family
            }

            Tag {
                objectName: "missingKey"
                visible: secret.modelData.missing
                text: qsTr("not in the file")
                tone: "negative"
            }

            Controls.Label {
                Layout.fillWidth: true
                textFormat: Text.PlainText
                text: "→ " + (secret.modelData.path || secret.modelData.name)
                elide: Text.ElideMiddle
                opacity: 0.75
            }

            Controls.Label {
                objectName: "secretAccess"
                visible: text.length > 0
                textFormat: Text.PlainText
                text: secret.modelData.access
                opacity: 0.75
                Accessible.name: qsTr("Owner and mode: %1").arg(secret.modelData.access)
            }

            Tag {
                visible: secret.modelData.user !== null
                text: secret.modelData.user || ""
            }

            Tag {
                objectName: "stagedSecret"
                visible: secret.modelData.staged
                text: qsTr("not applied")
                tone: "warning"
            }

            LabelButton {
                objectName: "useSecretIn"
                visible: secret.modelData.user === null && details.wholeSystem
                text: qsTr("Use in an Option…")
                icon.name: "lock"
                Accessible.name: qsTr("Use %1").arg(secret.modelData.name)

                onClicked: details.useRequested(secret.modelData.name)
            }

            LabelButton {
                objectName: "removeSecret"
                visible: secret.modelData.managed
                text: qsTr("Remove")
                icon.name: "edit-delete"
                Accessible.name: qsTr("Remove %1").arg(secret.modelData.name)

                onClicked: details.removeRequested(secret.modelData.user ?? "", secret.modelData.name)
            }
        }
    }

    UnusedKeys {
        objectName: "unusedKeys"
        Layout.fillWidth: true
        visible: details.file.whole_unused || details.file.unused.length > 0
        file: details.file
        canDeclare: details.canDeclare

        onDeclareRequested: keys => details.declareRequested(keys)
    }

    Controls.Label {
        text: qsTr("Can be decrypted by:")
        font: Kirigami.Theme.smallFont
        opacity: 0.75
    }

    Repeater {
        model: details.file.recipients

        delegate: RowLayout {
            id: recipient

            required property string modelData

            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Controls.Label {
                objectName: "recipient"
                Layout.fillWidth: true
                Layout.maximumWidth: Math.ceil(implicitWidth)
                textFormat: Text.PlainText
                elide: Text.ElideMiddle
                text: recipient.modelData
                font: Kirigami.Theme.smallFont
                opacity: 0.75
            }

            LabelButton {
                id: copyButton

                objectName: "copyRecipient"
                text: qsTr("Copy Key")
                display: Controls.AbstractButton.IconOnly
                icon.name: "edit-copy"
                flat: true
                Controls.ToolTip.visible: copyButton.hovered || copyButton.visualFocus
                Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                Controls.ToolTip.text: copyButton.text

                onClicked: clipboard.copyText(recipient.modelData)
            }
        }
    }

    Clipboard {
        id: clipboard
    }

    Flow {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        LabelButton {
            objectName: "updateKeys"
            text: qsTr("Update Recipients")
            icon.name: "view-refresh"
            enabled: details.hasRules
            Controls.ToolTip.visible: hovered || visualFocus
            Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
            Controls.ToolTip.text: qsTr("Encrypt the file for the keys that .sops.yaml lists now")

            onClicked: details.updateKeysRequested()
        }

        LabelButton {
            objectName: "trackFile"
            visible: details.file.untracked
            text: qsTr("Add to Git")
            icon.name: "list-add"

            onClicked: details.trackRequested()
        }
    }

    // A disabled button shows no tooltip.
    Controls.Label {
        objectName: "rulesMissing"
        Layout.fillWidth: true
        visible: !details.hasRules
        wrapMode: Text.Wrap
        text: qsTr("sops needs a .sops.yaml that says who can decrypt")
        font: Kirigami.Theme.smallFont
        opacity: 0.75
    }
}
