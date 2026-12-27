pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/sections.js" as Sections
import "caches"

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var system: page.app.systemModel
    readonly property var inputsModel: page.app.inputsModel
    readonly property var caches: page.inputsModel.caches
    readonly property bool targetReady: page.system.target_ready
    readonly property bool canAdd: page.caches.loaded && page.caches.enabled && page.caches.error.length === 0
    readonly property alias cacheSheet: sheet
    readonly property list<string> problems: [page.caches.error, page.caches.local_error].filter(text => text.length > 0)

    // The section that led here, set by the navigation.
    property string cameFrom: "inputs"

    title: qsTr("Binary Caches")

    actions: [
        Kirigami.Action {
            objectName: "cachesBack"
            text: qsTr("Back to %1").arg(Sections.find(page.cameFrom).title)
            icon.name: "go-previous"

            onTriggered: page.app.showSection(page.cameFrom)
        },
        Kirigami.Action {
            objectName: "addCache"
            text: qsTr("Add Cache…")
            icon.name: "list-add"
            enabled: page.canAdd
            tooltip: qsTr("Let Nix download packages from another cache")

            onTriggered: sheet.openFor("", "")
        },
        Kirigami.Action {
            text: qsTr("Refresh")
            icon.name: "view-refresh"
            enabled: !page.caches.loading && page.targetReady
            displayHint: Kirigami.DisplayHint.IconOnly
            tooltip: qsTr("Read the settings of the host and of Nix again")

            onTriggered: page.inputsModel.load_caches()
        }
    ]

    PageLoad {
        owner: page
        targetReady: page.targetReady
        running: page.system.running
        loaded: page.caches.loaded

        onLoad: page.inputsModel.load_caches()
    }

    AddCacheSheet {
        id: sheet

        app: page.app
    }

    ListView {
        id: list

        objectName: "cacheList"
        model: page.caches.rows
        currentIndex: -1

        header: ListHeader {
            spacing: Kirigami.Units.smallSpacing

            Controls.Label {
                Layout.fillWidth: true
                Layout.margins: Kirigami.Units.largeSpacing
                Layout.bottomMargin: 0
                visible: list.count > 0
                opacity: 0.75
                wrapMode: Text.Wrap
                text: qsTr("Nix downloads packages from these servers instead of building them. It only accepts what is signed with one of the public keys.")
            }

            InlineMessage {
                objectName: "cachesDisabled"
                Layout.fillWidth: true
                Layout.margins: Kirigami.Units.largeSpacing
                Layout.bottomMargin: 0
                visible: page.caches.loaded && !page.caches.enabled
                type: Kirigami.MessageType.Information
                text: qsTr("nix.enable is off for this host, so its configuration does not set up Nix and no cache can be added here. With Determinate Nix, use the option determinateNix.customSettings or the file /etc/nix/nix.custom.conf.")
            }

            ErrorMessage {
                Layout.fillWidth: true
                Layout.margins: Kirigami.Units.largeSpacing
                Layout.bottomMargin: 0
                problems: page.problems
            }
        }
        delegate: CacheRow {
            id: row

            host: page.system.host
            isHere: page.caches.is_here
            canAdd: page.canAdd

            onTestRequested: page.inputsModel.test_cache(row.modelData.address)
            onKeyRequested: sheet.openFor(row.modelData.address, "")
            onPlaceRequested: (file, line) => page.app.optionModel.open_in_editor(file, line)
        }
        footer: ColumnLayout {
            width: ListView.view ? ListView.view.width : 0
            spacing: Kirigami.Units.smallSpacing
            visible: page.caches.keys.length > 0

            SectionHeading {
                Layout.leftMargin: Kirigami.Units.largeSpacing
                text: qsTr("Public Keys")
            }

            Repeater {
                model: page.caches.keys

                delegate: KeyRow {
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.largeSpacing
                    Layout.rightMargin: Kirigami.Units.largeSpacing
                    host: page.system.host
                }
            }
        }

        LoadingMessage {
            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            visible: list.count === 0
            busy: !page.caches.loaded
            icon.name: page.caches.loaded ? "internet-services" : ""
            text: page.caches.loaded ? qsTr("No binary cache") : qsTr("Reading the binary caches…")
            explanation: page.caches.loaded ? qsTr("Nix builds every package on this machine.") : ""

            helpfulAction: Kirigami.Action {
                enabled: page.canAdd
                text: qsTr("Add Cache…")
                icon.name: "list-add"

                onTriggered: sheet.openFor("", "")
            }
        }
    }
}
