pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "exceptions.js" as Exceptions

Controls.ItemDelegate {
    id: row

    required property string key
    required property string kind
    required property string name
    required property string change_type
    required property string before
    required property string after
    required property string check
    required property string check_message
    required property string priority
    required property string mode
    required property string host
    required property string note
    required property string specialisation
    required property string user
    required property bool adds
    readonly property string settings: [row.user.length > 0 ? qsTr("for user %1").arg(row.user) : "", settingText.summary(row.priority, row.mode, row.host, row.specialisation)].filter(part => part.length > 0).join(" · ")

    signal unstageRequested
    signal optionOpened
    signal packageOpened

    function customisedText(): string {
        switch (row.after) {
        case "package":
            return qsTr("Customise: %1").arg(row.note);
        case "overlay":
            return qsTr("Customise everywhere: %1").arg(row.note);
        default:
            return qsTr("The package of nixpkgs again");
        }
    }

    Layout.fillWidth: true
    focusPolicy: Qt.StrongFocus

    contentItem: RowLayout {
        spacing: Kirigami.Units.largeSpacing

        Kirigami.Icon {
            source: {
                switch (row.change_type) {
                case "add":
                case "take":
                    return "list-add";
                case "update":
                    return "system-upgrade";
                case "remove":
                    return "list-remove";
                case "reset":
                    return "edit-delete";
                default:
                    return "document-edit";
                }
            }
            Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
            Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 0

            NameLabel {
                Layout.fillWidth: true
                name: Exceptions.nameOf(row.kind, row.name)
            }

            Controls.Label {
                Layout.fillWidth: true
                objectName: "stagedChangeValue"
                opacity: 0.75
                elide: Text.ElideRight
                textFormat: Text.PlainText
                text: {
                    if (row.kind === "customised")
                        return row.customisedText();
                    if (row.kind === "unfree-list")
                        return qsTr("Write it the way the nixpkgs of your flake reads it");

                    switch (row.change_type) {
                    case "add":
                        if (row.kind === "module")
                            return qsTr("Import from nixos-hardware");
                        if (Exceptions.isException(row.kind))
                            return qsTr("Let nixpkgs build it");
                        if (row.kind === "flake-module")
                            return qsTr("Import from the input");
                        return row.before.length > 0 ? qsTr("Normal package instead of the one from %1").arg(row.before) : qsTr("Add package");
                    case "remove":
                        if (row.kind === "module")
                            return qsTr("Remove the import from nixos-hardware");
                        if (Exceptions.isException(row.kind))
                            return qsTr("Do not let nixpkgs build it any more");
                        if (row.kind === "flake-module")
                            return qsTr("Remove the import from the input");
                        return row.before.length > 0 ? qsTr("Remove package from %1").arg(row.before) : qsTr("Remove package");
                    case "take":
                        return row.note.length > 0 ? Helpers.fill(qsTr("Take package from %1: %2"), row.after, row.note) : qsTr("Take package from %1").arg(row.after);
                    case "update":
                        return Helpers.fill(qsTr("Update from %1 to %2"), row.before, row.after);
                    case "reset":
                        return qsTr("Remove from DrakeFlake file (was %1)").arg(row.before);
                    default:
                        if (row.adds)
                            return row.before.length > 0 ? Helpers.fill(qsTr("Add %1 (was %2)"), row.after, row.before) : Helpers.fill(qsTr("Add %1"), row.after);
                        return row.before.length > 0 ? Helpers.fill(qsTr("%1  →  %2"), row.before, row.after) : Helpers.fill(qsTr("Set to %1"), row.after);
                    }
                }
            }

            Controls.Label {
                Layout.fillWidth: true
                visible: row.settings.length > 0
                textFormat: Text.PlainText
                text: row.settings
                elide: Text.ElideRight
                font: Kirigami.Theme.smallFont
                color: Kirigami.Theme.linkColor
            }

            CheckStatus {
                Layout.fillWidth: true
                visible: row.check.length > 0
                check: row.check
                message: row.check_message
            }
        }

        Controls.ToolButton {
            id: unstageButton

            text: qsTr("Unstage")
            display: Controls.AbstractButton.IconOnly
            Controls.ToolTip.visible: unstageButton.hovered || unstageButton.visualFocus
            Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
            Controls.ToolTip.text: unstageButton.text

            onClicked: row.unstageRequested()

            icon {
                name: "edit-undo"
                width: Kirigami.Units.iconSizes.sizeForLabels
                height: Kirigami.Units.iconSizes.sizeForLabels
            }
        }
    }

    onClicked: {
        if (row.kind === "option")
            row.optionOpened();
        else if (row.kind === "customised")
            row.packageOpened();
    }
    Keys.onReturnPressed: row.clicked()
    Keys.onEnterPressed: row.clicked()

    SettingText {
        id: settingText
    }
}
