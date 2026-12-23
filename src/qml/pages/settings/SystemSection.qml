pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

SettingsSection {
    id: section

    required property var system
    required property var setupModel
    readonly property var hostNames: section.system.hosts.map(host => host.name)
    readonly property string defaultFlake: section.system.capabilities.default_flake
    readonly property real labelWidth: Math.max(flakeLabel.implicitWidth, hostLabel.implicitWidth, outputLabel.implicitWidth, writesToLabel.implicitWidth)
    readonly property string startFolder: flakeField.text.trim() || section.defaultFlake
    readonly property bool canUse: flakeField.text.trim().length > 0

    signal browseFlake
    signal chooseOutputFile
    signal chooseOutputFolder
    signal setupRequested

    function setFlake(path: string): void {
        flakeField.text = path;
    }

    function setOutput(path: string): void {
        outputField.text = path;
    }

    function useSystem(): void {
        if (section.canUse)
            section.system.retarget(flakeField.text, hostField.text, outputField.text);
    }

    Kirigami.InlineMessage {
        Layout.fillWidth: true
        Layout.columnSpan: 2
        visible: section.system.target_error.length > 0
        type: Kirigami.MessageType.Error
        text: Helpers.richText(section.system.target_error)
    }

    SectionHeading {
        Layout.columnSpan: 2
        Layout.topMargin: 0
        text: qsTr("System")
    }

    FieldLabel {
        id: flakeLabel

        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("System flake:")
    }

    RowLayout {
        Layout.fillWidth: true

        Controls.TextField {
            id: flakeField

            objectName: "settingsFlake"
            Layout.fillWidth: true
            Layout.minimumWidth: Kirigami.Units.gridUnit * 14
            text: section.system.flake
            placeholderText: section.defaultFlake
            font.family: Kirigami.Theme.fixedWidthFont.family

            onAccepted: section.useSystem()
        }

        LabelButton {
            id: browseButton

            icon.name: "document-open-folder"
            text: qsTr("Browse…")
            display: Controls.AbstractButton.IconOnly
            Controls.ToolTip.visible: browseButton.hovered || browseButton.visualFocus
            Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
            Controls.ToolTip.text: qsTr("Choose the folder containing flake.nix")

            onClicked: section.browseFlake()
        }
    }

    FieldLabel {
        id: hostLabel

        Layout.minimumWidth: section.labelColumnWidth
        text: section.system.kind.length > 0 ? qsTr("Host (%1):").arg(section.system.kind) : qsTr("Host:")
    }

    RowLayout {
        Layout.fillWidth: true

        Controls.TextField {
            id: hostField

            // Typing is kept until the target host itself changes, so a busy state notify cannot undo it.
            property string shownHost: ""

            function syncHost(): void {
                hostField.shownHost = section.system.host;
                hostField.text = section.system.host;
            }

            objectName: "settingsHost"
            Layout.fillWidth: true
            Layout.minimumWidth: Kirigami.Units.gridUnit * 14

            Component.onCompleted: hostField.syncHost()
            onAccepted: section.useSystem()

            Connections {
                function onState_changed(): void {
                    if (section.system.host !== hostField.shownHost && !hostField.activeFocus)
                        hostField.syncHost();
                }

                target: section.system
            }
        }

        FilterPicker {
            objectName: "settingsHosts"
            visible: section.hostNames.length > 0
            options: section.hostNames.map(name => ({
                        value: name,
                        label: name
                    }))
            currentValue: hostField.text
            displayText: qsTr("Choose…")
            purpose: qsTr("Host")

            onPicked: value => hostField.text = value
        }
    }

    FieldLabel {
        id: outputLabel

        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Output file:")
    }

    RowLayout {
        Layout.fillWidth: true

        Controls.TextField {
            id: outputField

            objectName: "settingsOutput"
            Layout.fillWidth: true
            Layout.minimumWidth: Kirigami.Units.gridUnit * 14
            text: section.system.managed_setting
            placeholderText: qsTr("%1/drakeflake.nix (default)").arg(Helpers.trimSlash(section.setupModel.normalize_folder(section.startFolder)))
            font.family: Kirigami.Theme.fixedWidthFont.family

            onAccepted: section.useSystem()
        }

        LabelButton {
            id: chooseFileButton

            icon.name: "document-save-as"
            text: qsTr("Choose File…")
            display: Controls.AbstractButton.IconOnly
            Controls.ToolTip.visible: chooseFileButton.hovered || chooseFileButton.visualFocus
            Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
            Controls.ToolTip.text: qsTr("Choose the .nix file the app writes")

            onClicked: section.chooseOutputFile()
        }

        LabelButton {
            id: chooseFolderButton

            icon.name: "document-open-folder"
            text: qsTr("Choose Folder…")
            display: Controls.AbstractButton.IconOnly
            Controls.ToolTip.visible: chooseFolderButton.hovered || chooseFolderButton.visualFocus
            Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
            Controls.ToolTip.text: qsTr("Choose a folder. The app writes default.nix inside it (drakeflake.nix with a single-file layout)")

            onClicked: section.chooseOutputFolder()
        }

        LabelButton {
            id: defaultOutputButton

            icon.name: "edit-clear"
            text: qsTr("Use Default")
            display: Controls.AbstractButton.IconOnly
            enabled: outputField.text.length > 0
            Controls.ToolTip.visible: defaultOutputButton.hovered || defaultOutputButton.visualFocus
            Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
            Controls.ToolTip.text: qsTr("Write drakeflake.nix next to flake.nix")

            onClicked: outputField.text = ""
        }
    }

    FieldLabel {
        id: writesToLabel

        Layout.minimumWidth: section.labelColumnWidth
        visible: writesTo.visible
        text: qsTr("Writes to:")
    }

    Controls.Label {
        id: writesTo

        Layout.fillWidth: true
        visible: section.system.managed_path.length > 0
        textFormat: Text.PlainText
        text: section.system.managed_path
        font.family: Kirigami.Theme.fixedWidthFont.family
        wrapMode: Text.WrapAnywhere
        opacity: 0.75
    }

    Item {
    }

    Flow {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        LabelButton {
            text: qsTr("Use This System")
            icon.name: "dialog-ok-apply"
            highlighted: true
            enabled: section.canUse

            onClicked: section.useSystem()
        }

        LabelButton {
            text: qsTr("Refresh")
            icon.name: "view-refresh"

            onClicked: section.system.reload()
        }

        LabelButton {
            id: rebuildButton

            text: qsTr("Rebuild Caches")
            icon.name: "edit-clear-history"
            Controls.ToolTip.visible: rebuildButton.hovered || rebuildButton.visualFocus
            Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
            Controls.ToolTip.text: qsTr("Forget cached option, value and package indexes and evaluate everything again")

            onClicked: section.system.rebuild_caches()
        }

        LabelButton {
            text: qsTr("Setup Assistant…")
            icon.name: "tools-wizard"

            onClicked: section.setupRequested()
        }
    }
}
