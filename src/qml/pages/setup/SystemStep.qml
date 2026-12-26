pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

GridLayout {
    id: step

    required property bool scanning
    required property var candidates
    required property string flakePath
    required property string flakeRoot
    required property bool flakeLoaded
    required property bool loading
    required property bool targetReady
    required property string targetError
    required property var hostList
    required property string defaultFlake
    required property string host
    required property string hostKind
    required property string folder
    required property bool folderExists
    required property bool folderInFlake
    required property bool folderIsFlakeRoot
    // The saved output file that stays in use until another folder is chosen.
    required property string keptFile
    required property string folderError
    required property string layoutMode
    required property bool autoCommit
    required property bool watchFlake
    readonly property bool ready: step.targetReady && step.flakeLoaded
    readonly property string splitEntry: step.keptFile.replace(/.*\//, "") || (step.folderIsFlakeRoot ? "drakeflake.nix" : "default.nix")
    readonly property string partsFolder: step.splitEntry === "default.nix" ? "" : step.splitEntry.replace(/\.nix$/, "/")

    signal flakePathChosen(string path)
    signal browseFlake
    signal hostChosen(var host)
    signal folderEdited(string text)
    signal browseFolder
    signal createFolder
    signal layoutChosen(string mode)
    signal autoCommitChosen(bool checked)
    signal watchFlakeChosen(bool checked)

    columns: 2
    columnSpacing: Kirigami.Units.largeSpacing
    rowSpacing: Kirigami.Units.smallSpacing

    SectionHeading {
        Layout.columnSpan: 2
        Layout.topMargin: 0
        text: qsTr("System Flake")
        term: "flake"
    }

    FieldLabel {
        visible: step.scanning
        text: qsTr("Found:")
    }

    RowLayout {
        visible: step.scanning

        Controls.BusyIndicator {
            Layout.preferredWidth: Kirigami.Units.iconSizes.sizeForLabels
            Layout.preferredHeight: Kirigami.Units.iconSizes.sizeForLabels
            running: step.scanning
        }

        Controls.Label {
            text: qsTr("Looking for system flakes…")
        }
    }

    FieldLabel {
        visible: step.candidates.length > 0
        text: qsTr("Found:")
    }

    ColumnLayout {
        Layout.fillWidth: true
        visible: step.candidates.length > 0
        spacing: 0

        Repeater {
            model: step.candidates

            delegate: Controls.RadioButton {
                id: candidate

                required property string modelData

                text: candidate.modelData
                checked: step.flakePath === candidate.modelData

                // The style's label reads `&` as a mnemonic and guesses rich text, but this is a scanned path.
                contentItem: Controls.Label {
                    leftPadding: candidate.indicator.width + candidate.spacing
                    verticalAlignment: Text.AlignVCenter
                    textFormat: Text.PlainText
                    text: candidate.text
                }

                onToggled: {
                    if (candidate.checked)
                        step.flakePathChosen(candidate.modelData);
                }
            }
        }
    }

    FieldLabel {
        centered: true
        text: qsTr("Folder:")
    }

    RowLayout {
        Layout.fillWidth: true

        Controls.TextField {
            id: flakeField

            Layout.fillWidth: true
            text: step.flakePath
            placeholderText: qsTr("For example %1").arg(step.defaultFlake)
            Accessible.name: qsTr("System flake")

            onTextEdited: step.flakePathChosen(flakeField.text.trim())
        }

        LabelButton {
            icon.name: "document-open-folder"
            text: qsTr("Browse…")

            onClicked: step.browseFlake()
        }
    }

    Item {
    }

    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: step.flakePath.length > 0 && step.flakeRoot.length === 0
        type: Kirigami.MessageType.Warning
        text: qsTr("There is no flake.nix in this folder or above it.")
    }

    SectionHeading {
        Layout.columnSpan: 2
        visible: step.flakeLoaded
        text: qsTr("Host")
        term: "host"
    }

    Item {
        visible: step.loading
    }

    RowLayout {
        visible: step.loading

        Controls.BusyIndicator {
            Layout.preferredWidth: Kirigami.Units.iconSizes.sizeForLabels
            Layout.preferredHeight: Kirigami.Units.iconSizes.sizeForLabels
            running: step.loading
        }

        Controls.Label {
            text: qsTr("Reading the hosts of the flake…")
        }
    }

    Item {
        visible: step.flakeLoaded && step.targetError.length > 0
    }

    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: step.flakeLoaded && step.targetError.length > 0
        type: Kirigami.MessageType.Error
        text: Helpers.richText(step.targetError)
    }

    FieldLabel {
        visible: step.flakeLoaded && step.hostList.length > 0
        centered: true
        text: qsTr("Name:")
    }

    FilterPicker {
        id: hostBox

        objectName: "setupHost"
        Layout.minimumWidth: Kirigami.Units.gridUnit * 14
        visible: step.flakeLoaded && step.hostList.length > 0
        options: step.hostList.map(host => ({
                    value: Helpers.hostKey(host),
                    label: Helpers.hostLabel(host)
                }))
        // With several hosts and none matching this machine, no host is chosen yet, so none is shown as chosen.
        currentValue: Helpers.currentHostKey(step.hostList, step.host, step.hostKind)
        displayText: hostBox.currentLabel || qsTr("Choose…")
        purpose: qsTr("Host")

        onPicked: value => step.hostChosen(step.hostList.find(host => Helpers.hostKey(host) === value))
    }

    SectionHeading {
        Layout.columnSpan: 2
        visible: step.ready
        text: qsTr("Folder for the Generated Files")
        term: "generated-file"
    }

    Controls.Label {
        Layout.columnSpan: 2
        Layout.fillWidth: true
        visible: step.ready
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        // A default.nix in the flake's own folder would be its entry point, not an importable module.
        text: {
            if (step.keptFile.length > 0)
                return qsTr("The settings stay in %1. Choose a folder to write them somewhere else.").arg(step.keptFile);
            if (step.layoutMode === "single")
                return qsTr("The settings are written to drakeflake.nix in this folder. It must be inside the flake.");
            if (step.folderIsFlakeRoot)
                return qsTr("The settings are written to drakeflake.nix in this folder, with their parts in the drakeflake folder next to it. It must be inside the flake.");
            return qsTr("The settings are written to default.nix in this folder, with their parts next to it, so the folder itself is imported. It must be inside the flake.");
        }
    }

    FieldLabel {
        visible: step.ready
        centered: true
        text: qsTr("Folder:")
    }

    RowLayout {
        Layout.fillWidth: true
        visible: step.ready

        Controls.TextField {
            id: folderField

            Layout.fillWidth: true
            text: step.folder
            placeholderText: step.flakeRoot
            Accessible.name: qsTr("Folder for the generated files")

            onTextEdited: step.folderEdited(folderField.text)
        }

        LabelButton {
            icon.name: "document-open-folder"
            text: qsTr("Browse…")

            onClicked: step.browseFolder()
        }

        LabelButton {
            visible: !step.folderExists && step.folderInFlake
            icon.name: "folder-new"
            text: qsTr("Create Folder")

            onClicked: step.createFolder()
        }
    }

    Item {
        visible: folderMessage.visible
    }

    Kirigami.InlineMessage {
        id: folderMessage

        Layout.fillWidth: true
        visible: step.ready && (step.folderError.length > 0 || !step.folderInFlake || !step.folderExists)
        type: step.folderError.length > 0 || !step.folderInFlake ? Kirigami.MessageType.Error : Kirigami.MessageType.Warning
        text: Helpers.richText(step.folderError.length > 0 ? step.folderError : !step.folderInFlake ? qsTr("The folder must be inside the flake (%1).").arg(step.flakeRoot) : qsTr("This folder does not exist yet."))
    }

    SectionHeading {
        Layout.columnSpan: 2
        visible: step.ready
        text: qsTr("File Layout")
    }

    FieldLabel {
        visible: step.ready
        text: qsTr("Layout:")
    }

    ColumnLayout {
        Layout.fillWidth: true
        visible: step.ready
        spacing: Kirigami.Units.smallSpacing

        Repeater {
            model: [
                {
                    value: "area-module",
                    text: qsTr("Area and module"),
                    example: `${step.splitEntry} + ${step.partsFolder}services/openssh.nix, ${step.partsFolder}networking/firewall.nix`
                },
                {
                    value: "area",
                    text: qsTr("By area"),
                    example: `${step.splitEntry} + ${step.partsFolder}services.nix, ${step.partsFolder}networking.nix`
                },
                {
                    value: "single",
                    text: qsTr("Single file"),
                    example: step.keptFile.length > 0 ? step.splitEntry : "drakeflake.nix"
                }
            ]

            delegate: ColumnLayout {
                id: layoutChoice

                required property var modelData

                Layout.fillWidth: true
                spacing: 0

                Controls.RadioButton {
                    text: layoutChoice.modelData.text
                    checked: step.layoutMode === layoutChoice.modelData.value

                    onToggled: {
                        if (checked)
                            step.layoutChosen(layoutChoice.modelData.value);
                    }
                }

                Controls.Label {
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.gridUnit * 2
                    wrapMode: Text.Wrap
                    font.family: Kirigami.Theme.fixedWidthFont.family
                    font.pointSize: Kirigami.Theme.smallFont.pointSize
                    opacity: 0.75
                    objectName: "layoutExample"
                    textFormat: Text.PlainText
                    text: layoutChoice.modelData.example
                }
            }
        }

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            textFormat: Text.PlainText
            text: qsTr("You can change this and add your own rules later in Settings.")
        }
    }

    SectionHeading {
        Layout.columnSpan: 2
        visible: step.ready
        text: qsTr("Automation")
    }

    FieldLabel {
        visible: step.ready
        text: qsTr("On apply:")
    }

    CommitFields {
        Layout.fillWidth: true
        visible: step.ready
        autoCommit: step.autoCommit

        onAutoCommitChosen: checked => step.autoCommitChosen(checked)
    }

    FieldLabel {
        visible: step.ready
        text: qsTr("In the background:")
    }

    WatchFields {
        Layout.fillWidth: true
        visible: step.ready
        watchFlake: step.watchFlake

        onWatchFlakeChosen: checked => step.watchFlakeChosen(checked)
    }
}
