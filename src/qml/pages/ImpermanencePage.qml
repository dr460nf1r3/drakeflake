pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "impermanence"

Kirigami.Page {
    id: page

    required property var app
    readonly property var system: page.app.systemModel
    readonly property var changes: page.app.changeModel
    readonly property var model: page.app.persistenceModel
    readonly property bool targetReady: page.system.target_ready
    readonly property var userList: page.system.home_users
    property string message: ""
    property string scopeUser: ""
    property string dismissedScanError: ""
    readonly property string notice: page.message.length > 0 ? page.message : page.model.scan_error === page.dismissedScanError ? "" : page.model.scan_error

    function stage(change: var): void {
        if (change.error) {
            page.message = change.error;
            return;
        }

        page.message = "";

        if (change.input === "")
            page.changes.stage_reset(change.name);
        else
            page.message = page.changes.stage_setting(change.name, change.type, change.input, null);
    }

    function syncScope(user: string): void {
        page.scopeUser = user;
        page.model.set_scope(page.scopeUser === "" ? "system" : "home", page.scopeUser);
    }

    function scan(): void {
        page.dismissedScanError = "";
        page.model.scan(page.model.snapshot_offered ? snapshotField.text : "");
    }

    function dismissNotice(): void {
        if (page.message.length > 0)
            page.message = "";
        else
            page.dismissedScanError = page.model.scan_error;
    }

    title: qsTr("Impermanence")
    padding: Kirigami.Units.largeSpacing
    Kirigami.Theme.inherit: false
    Kirigami.Theme.colorSet: Kirigami.Theme.View

    actions: [
        Kirigami.Action {
            text: qsTr("Refresh")
            icon.name: "view-refresh"
            visible: page.model.error.length === 0
            enabled: !page.model.loading
            displayHint: Kirigami.DisplayHint.IconOnly
            tooltip: qsTr("Evaluate the persisted folders and files of your flake again")

            onTriggered: page.model.load()
        }
    ]
    header: Controls.Control {
        padding: Kirigami.Units.largeSpacing
        visible: page.model.available

        background: SearchHeaderBackground {
            clear: page.app.vibrancy
        }
        contentItem: Flow {
            spacing: Kirigami.Units.smallSpacing

            FilterPicker {
                objectName: "impermanenceScope"
                visible: page.userList.length > 0
                options: [
                    {
                        value: "",
                        label: qsTr("System")
                    }
                ].concat(page.userList.map(user => ({
                            value: user,
                            label: qsTr("Home Manager: %1").arg(user)
                        })))
                currentValue: page.scopeUser
                purpose: qsTr("Configuration to show")

                onPicked: value => page.syncScope(value)
            }

            Controls.Label {
                height: storageBox.height
                verticalAlignment: Text.AlignVCenter
                text: qsTr("Store in:")
            }

            FilterPicker {
                id: storageBox

                options: page.model.storages.map(storage => ({
                            value: storage,
                            label: storage
                        }))
                currentValue: page.model.storage
                purpose: qsTr("Store in")

                onPicked: value => page.model.set_storage(value)
            }

            Controls.Label {
                visible: snapshotField.visible
                height: snapshotField.height
                verticalAlignment: Text.AlignVCenter
                opacity: 0.75
                text: qsTr("Blank snapshot (btrfs):")
            }

            Controls.TextField {
                id: snapshotField

                objectName: "impermanenceSnapshot"
                visible: page.model.snapshot_offered
                width: Kirigami.Units.gridUnit * 12
                placeholderText: qsTr("root-blank")
                Accessible.name: qsTr("Blank snapshot (btrfs)")
                Controls.ToolTip.visible: snapshotField.hovered || snapshotField.activeFocus
                Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                Controls.ToolTip.text: qsTr("Subvolume your btrfs rollback restores, such as root-blank. Files in it come back after a reboot.")
                Accessible.description: qsTr("Subvolume your btrfs rollback restores, such as root-blank. Files in it come back after a reboot.")
            }

            Controls.Button {
                id: scanButton

                objectName: "impermanenceScan"
                text: qsTr("Scan Root File System")
                icon.name: "search"
                enabled: !page.model.scanning
                Controls.ToolTip.visible: scanButton.hovered || scanButton.visualFocus
                Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                Controls.ToolTip.text: qsTr("List what a reboot removes from the root file system. Asks for the administrator password.")
                Accessible.description: qsTr("List what a reboot removes from the root file system. Asks for the administrator password.")

                onClicked: page.scan()
            }
        }
    }

    onUserListChanged: {
        if (page.scopeUser !== "" && !page.userList.includes(page.scopeUser))
            page.syncScope("");
    }
    onTargetReadyChanged: {
        if (!page.targetReady)
            page.message = "";
    }

    PageLoad {
        owner: page
        targetReady: page.targetReady
        loaded: page.model.loading || (page.model.loaded && page.model.error.length === 0)

        onLoad: page.model.load()
    }

    LoadingMessage {
        anchors.centerIn: parent
        width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
        visible: !page.model.loaded && page.system.target_error.length === 0
        text: qsTr("Reading the persisted folders and files…")
    }

    NoSystemMessage {
        anchors.centerIn: parent
        width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
        visible: !page.model.available && page.system.target_error.length > 0
        app: page.app
    }

    Kirigami.PlaceholderMessage {
        objectName: "impermanenceMissing"
        anchors.centerIn: parent
        width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
        visible: page.model.loaded && !page.model.available && page.system.target_error.length === 0
        icon.name: "window-pin"
        text: page.model.error.length > 0 ? qsTr("The persisted folders could not be read") : qsTr("This host does not use impermanence")
        explanation: page.model.error.length > 0 ? Helpers.richText(page.model.error) : qsTr("Import the impermanence module (nixosModules.impermanence) in your flake. This page then lists what your host keeps and what a reboot removes.")

        helpfulAction: Kirigami.Action {
            text: page.model.error.length > 0 ? qsTr("Refresh") : qsTr("Open Inputs")
            icon.name: page.model.error.length > 0 ? "view-refresh" : "go-next"

            onTriggered: {
                if (page.model.error.length > 0)
                    page.model.load();
                else
                    page.app.showSection("inputs");
            }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        visible: page.model.available
        spacing: Kirigami.Units.smallSpacing

        InlineMessage {
            Layout.fillWidth: true
            objectName: "impermanenceNotice"
            visible: page.notice.length > 0
            type: Kirigami.MessageType.Error
            text: Helpers.richText(page.notice)

            // The built-in close button writes `visible` and ends its binding.
            actions: [
                Kirigami.Action {
                    text: qsTr("Dismiss")
                    icon.name: "dialog-close"
                    displayHint: Kirigami.DisplayHint.IconOnly

                    onTriggered: page.dismissNotice()
                }
            ]
        }

        GridLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            columns: page.width > Kirigami.Units.gridUnit * 36 ? 2 : 1
            columnSpacing: Kirigami.Units.largeSpacing
            rowSpacing: Kirigami.Units.largeSpacing

            PersistedList {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.preferredWidth: 1
                model: page.model

                onUnpersist: (option, entry) => page.stage(page.model.unpersist(option, entry))
                onKeep: (option, entry) => page.stage(page.model.keep(option, entry))
            }

            EphemeralList {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.preferredWidth: 1
                model: page.model

                onScanRequested: page.scan()
                onPersist: (path, kind) => page.stage(page.model.persist(path, kind))
            }
        }
    }
}
