pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "settings"
import "../main/helpers.js" as Helpers

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var system: page.app.systemModel
    readonly property bool macos: page.system.capabilities.platform === "darwin"
    readonly property var settingsModel: page.app.settingsModel
    readonly property var setupModel: page.app.setupModel
    readonly property alias targetSheet: targetsSection.sheet
    readonly property real labelWidth: Math.max(systemSection.labelWidth, targetsSection.labelWidth, layoutSection.labelWidth, traySection.labelWidth, fleetSection.labelWidth, pullsSection.labelWidth, highlightSection.labelWidth, appearanceSection.labelWidth, loggingSection.labelWidth, applySection.labelWidth)

    title: qsTr("Settings")

    ColumnLayout {
        spacing: Kirigami.Units.gridUnit

        SystemSection {
            id: systemSection

            labelColumnWidth: page.labelWidth
            system: page.system
            setupModel: page.setupModel

            onBrowseFlake: flakePicker.open()
            onChooseOutputFile: outputFilePicker.open()
            onChooseOutputFolder: outputFolderPicker.open()
            onSetupRequested: page.app.setupOpen = true
        }

        TargetsSection {
            id: targetsSection

            labelColumnWidth: page.labelWidth
            targets: page.app.targetsModel
            setupModel: page.setupModel

            onSwitchRequested: name => page.app.targetGuard.request(name)
        }

        LayoutSection {
            id: layoutSection

            labelColumnWidth: page.labelWidth
            settingsModel: page.settingsModel
        }

        ApplySection {
            id: applySection

            labelColumnWidth: page.labelWidth
            settingsModel: page.settingsModel
        }

        TraySection {
            id: traySection

            labelColumnWidth: page.labelWidth
            settingsModel: page.settingsModel
            macos: page.macos
        }

        FleetSection {
            id: fleetSection

            labelColumnWidth: page.labelWidth
            fleetModel: page.app.fleetModel
        }

        PullsSection {
            id: pullsSection

            labelColumnWidth: page.labelWidth
            pullsModel: page.app.pullsModel
        }

        HighlightSection {
            id: highlightSection

            labelColumnWidth: page.labelWidth
            settingsModel: page.settingsModel
            desktopHighlightTheme: page.app.desktopHighlightTheme
            highlightTheme: page.app.highlightTheme
        }

        AppearanceSection {
            id: appearanceSection

            labelColumnWidth: page.labelWidth
            settingsModel: page.settingsModel
            macos: page.macos
        }

        LoggingSection {
            id: loggingSection

            labelColumnWidth: page.labelWidth
            settingsModel: page.settingsModel
        }
    }

    PortalPicker {
        id: outputFilePicker

        setupModel: page.setupModel
        purpose: "settings-output-file"
        folder: false
        title: qsTr("Choose the Generated .nix File")
        suggestedName: "drakeflake.nix"
        startFolder: systemSection.startFolder

        onPicked: path => systemSection.setOutput(path)
    }

    PortalPicker {
        id: outputFolderPicker

        setupModel: page.setupModel
        purpose: "settings-output-folder"
        title: qsTr("Choose the Folder for drakeflake.nix")
        startFolder: systemSection.startFolder

        onPicked: path => systemSection.setOutput(Helpers.trimSlash(path) + "/")
    }

    PortalPicker {
        id: flakePicker

        setupModel: page.setupModel
        purpose: "settings-flake"
        title: qsTr("Choose Your System Flake")
        startFolder: systemSection.startFolder

        onPicked: path => systemSection.setFlake(path)
    }
}
