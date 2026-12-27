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
    property string tab: "system"
    readonly property alias targetSheet: targetsSection.sheet
    readonly property real labelWidth: Math.max(systemSection.labelWidth, targetsSection.labelWidth, layoutSection.labelWidth, traySection.labelWidth, fleetSection.labelWidth, pullsSection.labelWidth, krunnerSection.labelWidth, highlightSection.labelWidth, appearanceSection.labelWidth, loggingSection.labelWidth, applySection.labelWidth)

    title: qsTr("Settings")
    padding: Kirigami.Units.largeSpacing

    header: SearchHeader {
        clear: page.app.vibrancy

        ViewTabs {
            objectName: "settingsTabs"
            Layout.fillWidth: true
            current: page.tab
            views: [
                {
                    name: "system",
                    title: qsTr("System"),
                    icon: "configure"
                },
                {
                    name: "notifications",
                    title: qsTr("Notifications"),
                    icon: "notifications"
                },
                {
                    name: "integrations",
                    title: qsTr("Integrations"),
                    icon: "network-connect"
                },
                {
                    name: "app",
                    title: qsTr("App"),
                    icon: "draw-brush"
                }
            ]

            onPicked: name => page.tab = name
        }
    }

    onTabChanged: page.flickable.contentY = 0

    ColumnLayout {
        spacing: Kirigami.Units.gridUnit

        SystemSection {
            id: systemSection

            visible: page.tab === "system"
            labelColumnWidth: page.labelWidth
            system: page.system
            setupModel: page.setupModel
            tourAvailable: page.app.tour?.available === true

            onBrowseFlake: flakePicker.open()
            onChooseOutputFile: outputFilePicker.open()
            onChooseOutputFolder: outputFolderPicker.open()
            onSetupRequested: page.app.setupOpen = true
            onTourRequested: page.app.tour.start()
        }

        TargetsSection {
            id: targetsSection

            visible: page.tab === "system"
            labelColumnWidth: page.labelWidth
            targets: page.app.targetsModel
            setupModel: page.setupModel
            defaultFlake: page.system.capabilities.default_flake
            loadedFlake: page.system.flake
            loadedHost: page.system.host

            onSwitchRequested: name => page.app.targetGuard.request(name)
        }

        LayoutSection {
            id: layoutSection

            visible: page.tab === "system"
            labelColumnWidth: page.labelWidth
            settingsModel: page.settingsModel
        }

        ApplySection {
            id: applySection

            visible: page.tab === "system"
            labelColumnWidth: page.labelWidth
            settingsModel: page.settingsModel
        }

        TraySection {
            id: traySection

            visible: page.tab === "notifications"
            labelColumnWidth: page.labelWidth
            settingsModel: page.settingsModel
            macos: page.macos
        }

        FleetSection {
            id: fleetSection

            visible: page.tab === "integrations" && page.app.fleetModel.available === true
            labelColumnWidth: page.labelWidth
            fleetModel: page.app.fleetModel
        }

        PullsSection {
            id: pullsSection

            visible: page.tab === "integrations"
            labelColumnWidth: page.labelWidth
            pullsModel: page.app.pullsModel
        }

        KrunnerSection {
            id: krunnerSection

            visible: page.tab === "integrations" && !page.macos
            labelColumnWidth: page.labelWidth
            settingsModel: page.settingsModel
        }

        HighlightSection {
            id: highlightSection

            visible: page.tab === "app"
            labelColumnWidth: page.labelWidth
            settingsModel: page.settingsModel
            desktopHighlightTheme: page.app.desktopHighlightTheme
            highlightTheme: page.app.highlightTheme
        }

        AppearanceSection {
            id: appearanceSection

            visible: page.tab === "app"
            labelColumnWidth: page.labelWidth
            settingsModel: page.settingsModel
            macos: page.macos
        }

        LoggingSection {
            id: loggingSection

            visible: page.tab === "app"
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
