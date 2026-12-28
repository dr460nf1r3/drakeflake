pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "setup"
import "../main/helpers.js" as Helpers
import "../main/kinds.js" as Kinds
import "setup/steps.js" as Steps

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var system: page.app.systemModel
    readonly property var settingsModel: page.app.settingsModel
    readonly property var setupModel: page.app.setupModel
    property int step: Steps.requirements
    readonly property var candidates: page.setupModel.flake_candidates
    readonly property bool scanning: page.setupModel.flake_scanning
    readonly property var hostList: page.system.hosts
    readonly property string defaultFlake: page.system.capabilities.default_flake
    // Opened again from Settings, the assistant starts with the loaded system.
    readonly property string systemRoot: page.setupModel.needs_setup || page.system.flake.length === 0 ? "" : page.setupModel.flake_root(page.system.flake)
    property string flakePath: page.systemRoot || (page.candidates.length > 0 ? page.candidates[0] : "")
    readonly property string flakeRoot: page.flakePath.length > 0 ? page.setupModel.flake_root(page.flakePath) : ""
    property string loadedFlake: ""
    readonly property bool loading: page.loadedFlake.length > 0 && !page.system.target_ready && page.system.target_error.length === 0
    // The folder field starts with the folder of the saved output file, and an untouched field keeps that file.
    property bool folderChosen: false
    property string chosenFolder: ""
    readonly property string savedOutput: page.system.managed_setting
    readonly property string savedFile: page.savedOutput.length > 0 ? page.system.managed_path : ""
    readonly property string folder: page.folderChosen ? page.chosenFolder : page.savedFile.replace(/\/[^/]*$/, "")
    readonly property string effectiveFolder: page.setupModel.effective_folder(page.folder, page.flakeRoot)
    property int folderRevision: 0
    readonly property bool folderExists: page.folderRevision >= 0 && page.effectiveFolder.length > 0 && page.setupModel.folder_exists(page.effectiveFolder)
    readonly property bool folderInFlake: page.folderRevision >= 0 && page.flakeRoot.length > 0 && page.setupModel.folder_in_flake(page.effectiveFolder, page.flakeRoot)
    readonly property bool flakeCurrent: page.loadedFlake.length > 0 && page.flakeRoot === page.loadedFlake
    readonly property bool canUseFlake: page.flakeRoot.length > 0 && (page.flakeRoot !== page.loadedFlake || page.system.target_error.length > 0)
    readonly property bool canContinue: page.system.target_ready && page.flakeCurrent && page.folderInFlake && page.folderExists
    readonly property string missing: {
        if (page.step === Steps.importing)
            return page.setupModel.import_status === Kinds.importImported ? "" : qsTr("Check the import first, or finish later.");
        if (page.step === Steps.requirements || page.canContinue || page.canUseFlake)
            return "";
        if (page.flakeRoot.length === 0)
            return qsTr("Choose a folder with a flake.nix.");
        if (page.loading)
            return qsTr("Reading the hosts of the flake…");
        if (!page.system.target_ready)
            return qsTr("Choose a host.");
        return page.folderInFlake ? qsTr("Create the folder for the generated files.") : qsTr("Choose a folder inside the flake for the generated files.");
    }
    property string folderError: ""
    property string layoutMode: page.settingsModel.layout_mode
    property bool autoCommit: page.settingsModel.auto_commit
    property bool watchFlake: page.settingsModel.tray_settings.watch_flake === true

    signal finished
    signal cancelled

    function loadFlake(): void {
        if (!page.canUseFlake)
            return;

        const same = page.setupModel.flake_root(page.system.flake) === page.flakeRoot;
        page.loadedFlake = page.flakeRoot;

        if (page.system.target_ready && same)
            return;

        if (!same)
            page.folderChosen = false;

        page.system.retarget(page.flakeRoot, same ? page.system.host : "", same ? page.savedOutput : "", "");
    }

    function chooseFolder(path: string): void {
        page.chosenFolder = path;
        page.folderChosen = true;
        page.folderError = "";
    }

    function createFolder(): void {
        page.folderError = page.setupModel.create_folder(page.effectiveFolder);
        page.folderRevision++;
    }

    function useSystem(): void {
        const chosen = page.effectiveFolder === page.flakeRoot ? "" : Helpers.trimSlash(page.effectiveFolder) + "/";
        page.folderError = page.settingsModel.set_layout(page.layoutMode, page.settingsModel.layout_rules);

        if (page.folderError.length > 0)
            return;

        page.settingsModel.set_auto_commit(page.autoCommit);
        page.settingsModel.set_tray_report("watch_flake", page.watchFlake);
        page.folderError = page.system.retarget(page.flakeRoot, page.system.host, page.folderChosen ? chosen : page.savedOutput, "");

        if (page.folderError.length > 0)
            return;

        page.step = Steps.importing;
    }

    // Enter works like in a dialog: a focused push button takes it, otherwise the highlighted footer button does.
    function activateDefault(): bool {
        const focused = page.Window.activeFocusItem as Controls.AbstractButton;

        if (focused && !focused.checkable) {
            focused.click();
            return true;
        }

        return setupFooter.activate();
    }

    title: qsTr("Set Up DrakeFlake")
    focus: true

    footer: SetupFooter {
        id: setupFooter

        step: page.step
        canContinue: page.canContinue
        canUseFlake: page.canUseFlake
        reason: page.missing
        canCancel: !page.setupModel.needs_setup
        imported: page.setupModel.import_status === Kinds.importImported

        onBack: page.step--
        onUseFlake: page.loadFlake()
        onNext: {
            if (page.step === Steps.requirements)
                page.step = Steps.system;
            else
                page.useSystem();
        }
        onFinish: page.finished()
        onCancel: page.cancelled()
    }

    Keys.onReturnPressed: event => {
        event.accepted = page.activateDefault();
    }
    Keys.onEnterPressed: event => {
        event.accepted = page.activateDefault();
    }
    Component.onCompleted: page.setupModel.scan_flakes()

    ColumnLayout {
        ColumnLayout {
            id: content

            objectName: "setupContent"
            Layout.alignment: Qt.AlignHCenter | Qt.AlignTop
            Layout.fillWidth: true
            Layout.maximumWidth: Kirigami.Units.gridUnit * 46
            Layout.topMargin: Math.max(0, Math.min(Kirigami.Units.gridUnit * 4, page.availableHeight - content.implicitHeight - Kirigami.Units.gridUnit))
            spacing: Kirigami.Units.gridUnit

            Logo {
                Layout.alignment: Qt.AlignHCenter
                Layout.preferredWidth: Kirigami.Units.iconSizes.huge
                Layout.preferredHeight: Kirigami.Units.iconSizes.huge
            }

            Kirigami.Heading {
                Layout.fillWidth: true
                level: 1
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                text: page.title
            }

            RowLayout {
                Layout.alignment: Qt.AlignHCenter
                spacing: Kirigami.Units.gridUnit

                Repeater {
                    model: [qsTr("Requirements"), qsTr("System"), qsTr("Import")]

                    delegate: Controls.Label {
                        required property string modelData
                        required property int index

                        text: qsTr("%1. %2").arg(index + 1, modelData)
                        font.bold: index === page.step
                        opacity: index === page.step ? 1 : 0.6
                        Accessible.name: index === page.step ? qsTr("%1, current step %2 of 3").arg(modelData, index + 1) : qsTr("%1, step %2 of 3").arg(modelData, index + 1)
                    }
                }
            }

            Card {
                Layout.fillWidth: true
                padding: Kirigami.Units.gridUnit

                contentItem: ColumnLayout {
                    RequirementsStep {
                        Layout.fillWidth: true
                        visible: page.step === Steps.requirements
                        scanning: page.scanning
                        foundFlake: page.candidates.length > 0 || page.flakeRoot.length > 0
                        darwin: page.system.capabilities.platform === "darwin"
                    }

                    SystemStep {
                        Layout.fillWidth: true
                        visible: page.step === Steps.system
                        scanning: page.scanning
                        candidates: page.candidates
                        flakePath: page.flakePath
                        flakeRoot: page.flakeRoot
                        flakeLoaded: page.flakeCurrent
                        loading: page.loading
                        targetReady: page.system.target_ready
                        targetError: page.system.target_error
                        hostList: page.hostList
                        defaultFlake: page.defaultFlake
                        host: page.system.host
                        hostKind: page.system.kind
                        folder: page.folder
                        folderExists: page.folderExists
                        folderInFlake: page.folderInFlake
                        folderIsFlakeRoot: page.effectiveFolder === page.flakeRoot
                        keptFile: !page.folderChosen && page.savedOutput.endsWith(".nix") ? page.savedFile : ""
                        folderError: page.folderError
                        layoutMode: page.layoutMode
                        autoCommit: page.autoCommit
                        watchFlake: page.watchFlake

                        onFlakePathChosen: path => page.flakePath = path
                        onBrowseFlake: flakePicker.open()
                        onHostChosen: host => page.folderError = page.system.retarget(page.flakeRoot, host.name, page.savedOutput, host.kind)
                        onFolderEdited: text => page.chooseFolder(text)
                        onBrowseFolder: folderPicker.open()
                        onCreateFolder: page.createFolder()
                        onLayoutChosen: mode => page.layoutMode = mode
                        onAutoCommitChosen: checked => page.autoCommit = checked
                        onWatchFlakeChosen: checked => page.watchFlake = checked
                    }

                    ImportStep {
                        Layout.fillWidth: true
                        visible: page.step === Steps.importing
                        setupModel: page.setupModel
                        host: page.system.host
                        wholeSystem: page.system.capabilities.whole_system !== false
                        targetReady: page.system.target_ready
                        highlightTheme: page.app.highlightTheme
                    }
                }
            }
        }
    }

    PortalPicker {
        id: flakePicker

        setupModel: page.setupModel
        purpose: "setup-flake"
        title: qsTr("Choose Your System Flake")
        startFolder: page.flakePath || page.defaultFlake

        onPicked: path => page.flakePath = path
    }

    PortalPicker {
        id: folderPicker

        setupModel: page.setupModel
        purpose: "setup-folder"
        title: qsTr("Choose the Folder for the Generated Files")
        startFolder: page.effectiveFolder || page.flakeRoot

        onPicked: path => {
            page.chooseFolder(path);
            page.folderRevision++;
        }
    }
}
