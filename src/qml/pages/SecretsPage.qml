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
    readonly property alias declareDialog: declareSheet
    readonly property var secrets: page.app.secretsModel
    property string query: ""
    property string openFile: ""
    property var picked: []
    readonly property var found: {
        void page.secrets.ready;
        void page.app.changeModel.revision;
        return page.secrets.search(page.query);
    }
    readonly property var chosen: page.picked.filter(file => page.found.rows.some(row => row.file === file))

    function focusSearch(): void {
        searchField.forceActiveFocus();
    }

    function noteStaged(text: string): void {
        page.app.showPassiveNotification(text, "long", qsTr("Show Changes"), () => page.app.showSection("changes"));
    }

    function remove(user: string, name: string): void {
        const problem = page.secrets.remove(user, name);

        if (problem.length > 0)
            page.app.showPassiveNotification(Helpers.richText(problem), "long");
        else
            page.noteStaged(qsTr("Removal staged. It takes effect after you apply the changes."));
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
            text: qsTr("New File…")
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
            tooltip: qsTr("Look for encrypted files and read the secrets of the host again")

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
            objectName: "secretsUnsupported"
            Layout.fillWidth: true
            visible: page.secrets.host.known && page.secrets.host.scopes.length === 0
            type: Kirigami.MessageType.Information
            text: page.secrets.host.agenix ? qsTr("This host uses agenix. This page only supports sops, so it cannot show or declare the secrets of agenix.") : qsTr("This host does not load the sops-nix module, so no secret can be declared.")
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

    PageLoad {
        owner: page
        targetReady: page.app.systemModel.target_ready

        onLoad: page.secrets.load()
    }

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

    DeclareSheet {
        id: declareSheet

        secrets: page.secrets

        onStaged: count => page.noteStaged(count === 1 ? qsTr("The secret is staged. It works after you apply the changes.") : qsTr("%1 secrets are staged. They work after you apply the changes.").arg(count))
    }

    UseSecretSheet {
        id: useSheet

        app: page.app

        onStaged: page.noteStaged(qsTr("The option is staged. It works after you apply the changes."))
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
            canDeclare: page.secrets.host.scopes.length > 0
            wholeSystem: page.secrets.host.whole_system

            onClicked: page.openFile = row.open ? "" : row.modelData.file
            onPickRequested: on => page.pick(row.modelData.file, on)
            onEditRequested: page.secrets.edit([row.modelData.file])
            onDeclareRequested: keys => declareSheet.show(row.modelData, keys)
            onUseRequested: name => useSheet.showSecret(name)
            onRemoveRequested: (user, name) => page.remove(user, name)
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
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            visible: !page.secrets.ready && page.app.systemModel.target_error.length === 0
            text: qsTr("Looking for encrypted files…")
        }

        NoSystemMessage {
            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            visible: !page.secrets.ready && page.app.systemModel.target_error.length > 0
            app: page.app
        }

        Kirigami.PlaceholderMessage {
            objectName: "secretsPlaceholder"
            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            visible: list.count === 0 && page.secrets.ready
            icon.name: "lock"
            text: page.query.length > 0 ? qsTr("No matches") : qsTr("No encrypted files")
            explanation: page.query.length > 0 ? "" : qsTr("Files of this flake that are encrypted with sops appear here. The secrets are never decrypted by DrakeFlake.")

            helpfulAction: Kirigami.Action {
                enabled: page.query.length === 0 && page.secrets.has_rules
                text: qsTr("New File…")
                icon.name: "document-new"

                onTriggered: newSheet.show()
            }
        }
    }
}
