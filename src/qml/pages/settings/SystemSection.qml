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
    property bool tourAvailable: false
    readonly property string defaultFlake: section.system.capabilities.default_flake
    readonly property real labelWidth: Math.max(flakeLabel.implicitWidth, hostLabel.implicitWidth, outputLabel.implicitWidth, writesToLabel.implicitWidth)
    readonly property string startFolder: flakeField.text.trim() || section.defaultFlake
    readonly property bool canUse: flakeField.text.trim().length > 0 && !section.system.running
    // Empty while the name is typed, so the first host with the name is used.
    property string hostKind: ""
    // Not bound to the fields: what is typed stays until the target itself changes.
    readonly property string loadedTarget: [section.system.flake, section.system.host, section.system.kind, section.system.managed_setting].join("\n")

    signal browseFlake
    signal chooseOutputFile
    signal chooseOutputFolder
    signal setupRequested
    signal tourRequested

    function setFlake(path: string): void {
        flakeField.text = path;
    }

    function setOutput(path: string): void {
        outputField.text = path;
    }

    function useSystem(): void {
        if (section.canUse)
            refusal.problem = section.system.retarget(flakeField.text, hostField.text, outputField.text, section.hostKind);
    }

    function showTarget(): void {
        flakeField.text = section.system.flake;
        hostField.text = section.system.host;
        section.hostKind = section.system.kind;
        outputField.text = section.system.managed_setting;
        refusal.problem = "";
    }

    onLoadedTargetChanged: section.showTarget()

    Kirigami.InlineMessage {
        Layout.fillWidth: true
        Layout.columnSpan: section.columns
        visible: section.system.target_error.length > 0
        type: Kirigami.MessageType.Error
        text: Helpers.richText(section.system.target_error)
    }

    SectionHeading {
        Layout.columnSpan: section.columns
        Layout.topMargin: 0
        text: qsTr("Flake and Host")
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
            placeholderText: section.defaultFlake
            font.family: Kirigami.Theme.fixedWidthFont.family
            Accessible.name: qsTr("System flake")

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
        text: section.system.capabilities.whole_system === false ? qsTr("Host (Home Manager):") : section.system.kind.length > 0 ? qsTr("Host (%1):").arg(section.system.kind) : qsTr("Host:")
    }

    RowLayout {
        Layout.fillWidth: true

        Controls.TextField {
            id: hostField

            objectName: "settingsHost"
            Layout.fillWidth: true
            Layout.minimumWidth: Kirigami.Units.gridUnit * 14
            Accessible.name: qsTr("Host")

            onTextEdited: section.hostKind = ""
            onAccepted: section.useSystem()
        }

        FilterPicker {
            objectName: "settingsHosts"
            visible: section.system.hosts.length > 0
            options: section.system.hosts.map(host => ({
                        value: Helpers.hostKey(host),
                        label: Helpers.hostLabel(host)
                    }))
            currentValue: Helpers.currentHostKey(section.system.hosts, hostField.text, section.hostKind)
            displayText: qsTr("Choose…")
            purpose: qsTr("Host")

            onPicked: value => {
                const host = section.system.hosts.find(host => Helpers.hostKey(host) === value);
                hostField.text = host.name;
                section.hostKind = host.kind;
            }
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
            placeholderText: qsTr("%1/drakeflake.nix (default)").arg(Helpers.trimSlash(section.setupModel.normalize_folder(section.startFolder)))
            font.family: Kirigami.Theme.fixedWidthFont.family
            Accessible.name: qsTr("Output file")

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
            Controls.ToolTip.text: qsTr("Choose a folder. The app writes default.nix in it, or drakeflake.nix with a single file.")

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
            enabled: !section.system.running

            onClicked: section.system.reload()
        }

        LabelButton {
            id: rebuildButton

            text: qsTr("Rebuild Caches")
            icon.name: "edit-clear-history"
            enabled: !section.system.running
            Controls.ToolTip.visible: rebuildButton.hovered || rebuildButton.visualFocus
            Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
            Controls.ToolTip.text: qsTr("Forget cached option, value and package indexes and evaluate everything again")

            onClicked: section.system.rebuild_caches()
        }

        LabelButton {
            text: qsTr("Setup Assistant…")
            icon.name: "tools-wizard"
            enabled: !section.system.running

            onClicked: section.setupRequested()
        }

        LabelButton {
            objectName: "settingsTour"
            text: qsTr("Take the Tour")
            icon.name: "help-hint"
            enabled: section.tourAvailable

            onClicked: section.tourRequested()
        }
    }

    Item {
    }

    ErrorMessage {
        id: refusal

        objectName: "settingsRefusal"
        Layout.fillWidth: true
    }
}
