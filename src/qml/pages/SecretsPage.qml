pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "secrets"

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var secrets: page.app.secretsModel
    readonly property bool targetReady: page.app.systemModel.target_ready
    property string query: ""
    property string openFile: ""
    property var picked: []
    readonly property var found: {
        void page.secrets.ready;
        return page.secrets.search(page.query);
    }
    readonly property var chosen: page.picked.filter(file => page.found.rows.some(row => row.file === file))

    function load(): void {
        page.secrets.load();
    }

    function focusSearch(): void {
        searchField.forceActiveFocus();
    }

    function pick(file: string, on: bool): void {
        page.picked = page.picked.filter(other => other !== file).concat(on ? [file] : []);
    }

    title: qsTr("Secrets")

    actions: [
        Kirigami.Action {
            objectName: "editPicked"
            text: qsTr("Edit Selected (%1)").arg(page.chosen.length)
            icon.name: "document-edit"
            visible: page.chosen.length > 0
            tooltip: qsTr("Open the files in sops, one after the other")

            onTriggered: page.secrets.edit(page.chosen)
        },
        Kirigami.Action {
            objectName: "newSecretFile"
            text: qsTr("New File")
            icon.name: "document-new"
            enabled: page.secrets.has_rules
            tooltip: page.secrets.has_rules ? qsTr("Create an encrypted file with sops") : qsTr("sops needs a .sops.yaml that says who can decrypt")

            onTriggered: newSheet.show()
        },
        Kirigami.Action {
            text: qsTr("Refresh")
            icon.name: "view-refresh"
            enabled: !page.secrets.reading
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.secrets.load()
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy

        DebouncedSearchField {
            id: searchField

            objectName: "secretSearch"
            Layout.fillWidth: true
            placeholderText: qsTr("Search files, keys and secrets")

            onQueryCommitted: query => page.query = query
        }

        Kirigami.InlineMessage {
            objectName: "secretsElsewhere"
            Layout.fillWidth: true
            visible: page.found.elsewhere.length > 0
            type: page.found.elsewhere.some(secret => secret.plain) ? Kirigami.MessageType.Warning : Kirigami.MessageType.Information
            text: {
                const names = plain => page.found.elsewhere.filter(secret => secret.plain === plain).map(secret => Helpers.richText(secret.name)).join(", ");
                const parts = [];

                if (names(true).length > 0)
                    parts.push(qsTr("The file of these secrets is not encrypted: %1.").arg(names(true)));

                if (names(false).length > 0)
                    parts.push(qsTr("From a file outside this flake: %1.").arg(names(false)));

                return parts.join(" ");
            }
        }

        Kirigami.InlineMessage {
            objectName: "secretsUnknown"
            Layout.fillWidth: true
            visible: page.secrets.declared_error.length > 0
            type: Kirigami.MessageType.Warning
            text: qsTr("Which secrets the system uses is unknown: %1").arg(Helpers.richText(page.secrets.declared_error))
        }

        Kirigami.InlineMessage {
            objectName: "secretsError"
            Layout.fillWidth: true
            visible: page.secrets.error.length > 0
            type: Kirigami.MessageType.Error
            text: Helpers.richText(page.secrets.error)

            // The built-in close button writes `visible` and ends its binding.
            actions: [
                Kirigami.Action {
                    text: qsTr("Dismiss")
                    icon.name: "dialog-close"
                    displayHint: Kirigami.DisplayHint.IconOnly

                    onTriggered: page.secrets.dismiss_error()
                }
            ]
        }
    }

    // Later, since the drop of the old target can still wait in the mailbox of the model.
    onTargetReadyChanged: {
        if (page.targetReady && page.visible)
            Qt.callLater(page.load);
    }
    onVisibleChanged: {
        if (page.visible)
            page.load();
    }
    Component.onCompleted: page.load()

    // sops runs in another window, so the way back to this one is when a file can have changed.
    Connections {
        function onStateChanged(): void {
            if (page.visible && Application.state === Qt.ApplicationActive)
                page.secrets.refresh_files();
        }

        target: Application
    }

    NewSecretSheet {
        id: newSheet

        secrets: page.secrets
    }

    ListView {
        id: list

        objectName: "secretList"
        model: page.found.rows
        currentIndex: -1

        delegate: SecretFileRow {
            id: row

            open: page.openFile === row.modelData.file
            picked: page.picked.includes(row.modelData.file)
            hasRules: page.secrets.has_rules

            onClicked: page.openFile = row.open ? "" : row.modelData.file
            onPickRequested: on => page.pick(row.modelData.file, on)
            onEditRequested: page.secrets.edit([row.modelData.file])
            onUpdateKeysRequested: page.secrets.update_keys([row.modelData.file])
            onTrackRequested: page.secrets.add_to_git(row.modelData.file)
        }

        Keys.onReturnPressed: (list.currentItem as Controls.ItemDelegate)?.clicked()
        Keys.onEnterPressed: (list.currentItem as Controls.ItemDelegate)?.clicked()

        ClearSelection {
            view: list
        }

        LoadingMessage {
            objectName: "secretsLoading"
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: !page.secrets.ready && page.app.systemModel.target_error.length === 0
            text: qsTr("Looking for encrypted files…")
        }

        NoSystemMessage {
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: !page.secrets.ready && page.app.systemModel.target_error.length > 0
            app: page.app
        }

        Kirigami.PlaceholderMessage {
            objectName: "secretsPlaceholder"
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count === 0 && page.secrets.ready
            icon.name: "lock"
            text: page.query.length > 0 ? qsTr("No matches") : qsTr("No encrypted files")
            explanation: page.query.length > 0 ? "" : qsTr("Files of this flake that are encrypted with sops appear here. The secrets are never decrypted by DrakeFlake.")
        }
    }
}
