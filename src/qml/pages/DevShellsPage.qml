pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "devshells"
import "review"

// Names, packages and errors come from the files of a project, so they are only shown as plain text.
Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var devShells: page.app.devShellsModel
    readonly property var view: page.devShells.view
    readonly property alias newSheet: newSheet
    readonly property alias packageSheet: packageSheet
    readonly property alias picker: picker
    readonly property bool hasFolder: page.view.folder.length > 0
    readonly property bool hasFlake: page.view.contents === "flake"
    readonly property bool usable: page.hasFolder && page.view.contents !== "missing"
    readonly property bool idle: !page.app.systemModel.running && !page.view.planning
    readonly property bool canStart: page.usable && page.idle && !page.view.reading
    readonly property bool canForget: page.view.folders.some(folder => folder.path === page.view.folder && !folder.loaded)
    readonly property bool unread: page.hasFlake && !page.view.read && !page.view.reading
    readonly property bool unasked: page.unread && page.view.error.length === 0
    property string message: ""

    function review(): void {
        Helpers.push(page.app.pageStack, page.app.createPage(changes, {}));
    }

    function changePackage(shell: string, attr: string, add: bool): void {
        page.devShells.plan_package(shell, attr, add);
        page.review();
    }

    title: qsTr("Dev Shells")
    padding: Kirigami.Units.largeSpacing
    Kirigami.Theme.inherit: false
    Kirigami.Theme.colorSet: Kirigami.Theme.View

    actions: [
        Kirigami.Action {
            objectName: "newShell"
            text: qsTr("New Shell…")
            icon.name: "list-add"
            visible: page.hasFolder && !emptyArea.visible
            enabled: page.canStart
            tooltip: qsTr("Start a project in this folder, or get the lines for a flake.nix that exists")

            onTriggered: newSheet.show()
        },
        Kirigami.Action {
            objectName: "addFolder"
            text: qsTr("Add Folder…")
            icon.name: "document-open-folder"
            visible: page.hasFolder
            tooltip: qsTr("Show the shells of another project here")

            onTriggered: picker.open()
        },
        Kirigami.Action {
            objectName: "readShells"
            text: qsTr("Refresh")
            icon.name: "view-refresh"
            enabled: page.hasFlake && !page.view.reading && !page.unasked
            displayHint: Kirigami.DisplayHint.IconOnly
            tooltip: page.hasFlake ? qsTr("Read the dev shells of this folder again") : qsTr("There is no flake.nix to read")

            onTriggered: page.devShells.read()
        },
        Kirigami.Action {
            text: qsTr("Cleanup")
            icon.name: "edit-clear-all"
            tooltip: qsTr("Shells that direnv keeps, with their size")

            onTriggered: page.app.showSection("cleanup")
        }
    ]

    PageLoad {
        owner: page
        basis: page.app.systemModel.target_ready ? page.app.systemModel.flake : ""
        loaded: page.hasFolder

        onLoad: page.devShells.load()
    }

    PortalPicker {
        id: picker

        setupModel: page.app.setupModel
        purpose: "dev-shells"
        title: qsTr("Choose the Folder of a Project")

        onPicked: path => page.message = page.devShells.add(path)
    }

    NewShellSheet {
        id: newSheet

        app: page.app

        onReviewRequested: choice => {
            page.devShells.plan_new(choice);
            page.review();
        }
    }

    AddPackageSheet {
        id: packageSheet

        packages: page.app.packageModel

        onPicked: (shell, attr) => page.changePackage(shell, attr, true)
    }

    Component {
        id: changes

        ReviewPage {
            id: review

            app: page.app
            title: qsTr("Review Dev Shell")
            plan: page.view.plan
            busy: page.view.planning
            refused: page.view.plan.length === 0
            refusal: page.view.planError
            problem: page.view.plan.length > 0 ? page.view.planError : ""
            notes: [page.view.creates ? qsTr("A git repository is created in the folder first.") : "", page.view.allows ? qsTr("If the shell can be evaluated, direnv is allowed to load it whenever you enter the folder.") : ""].filter(note => note.length > 0)

            onConfirmed: {
                page.devShells.apply_plan();

                if (page.view.plan.length === 0)
                    page.app.pageStack.removePage(review);
            }
            onClosed: {
                page.devShells.drop_plan();
                page.app.pageStack.removePage(review);
            }
        }
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        RowLayout {
            Layout.fillWidth: true
            visible: page.view.folders.length > 0
            spacing: Kirigami.Units.smallSpacing

            FilterPicker {
                objectName: "shellFolder"
                Layout.fillWidth: true
                Layout.maximumWidth: Kirigami.Units.gridUnit * 30
                options: page.view.folders.map(folder => ({
                            label: folder.path,
                            value: folder.path,
                            hint: folder.loaded ? qsTr("The flake that is loaded") : ""
                        }))
                currentValue: page.view.folder
                displayText: page.hasFolder ? page.view.folder : qsTr("Choose a folder")
                purpose: qsTr("Folder")

                onPicked: value => page.devShells.choose(value)
            }

            IconButton {
                objectName: "forgetFolder"
                visible: page.canForget
                text: qsTr("Take the folder out of this list. Its files stay.")
                icon.name: "list-remove"

                onClicked: page.devShells.forget(page.view.folder)
            }
        }

        ErrorMessage {
            objectName: "shellMessage"
            Layout.fillWidth: true
            problem: page.message

            actions: [
                Kirigami.Action {
                    text: qsTr("Dismiss")
                    icon.name: "dialog-close"
                    displayHint: Kirigami.DisplayHint.IconOnly

                    onTriggered: page.message = ""
                }
            ]
        }

        ShellOutcome {
            Layout.fillWidth: true
            outcome: page.view.outcome
            problem: page.view.planError
            idle: page.idle

            onUndoRequested: page.devShells.undo()
            onDismissRequested: page.devShells.dismiss()
        }

        InlineMessage {
            objectName: "shellNoGit"
            Layout.fillWidth: true
            visible: page.unasked
            type: Kirigami.MessageType.Warning
            text: qsTr("This folder is not in a git repository. Nix copies all of it to the store when it reads the shells, with build output and any secret in it. Every user of this computer can read the store.")

            actions: [
                Kirigami.Action {
                    objectName: "readAnyway"
                    text: qsTr("Read Anyway")
                    icon.name: "view-refresh"

                    onTriggered: page.devShells.read()
                }
            ]
        }

        ErrorMessage {
            objectName: "shellError"
            Layout.fillWidth: true
            problem: page.view.error
        }

        Repeater {
            model: page.view.shells

            delegate: ShellRow {
                id: row

                Layout.fillWidth: true
                idle: page.idle

                onOpenRequested: page.message = page.devShells.open_shell(row.modelData.name)
                onAddRequested: packageSheet.show(row.modelData.name)
                onRemoveRequested: attr => page.changePackage(row.modelData.name, attr, false)
            }
        }

        Controls.Label {
            objectName: "otherPlatforms"
            Layout.fillWidth: true
            visible: page.view.otherPlatforms > 0
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: page.view.otherPlatforms === 1 ? qsTr("The flake has shells for one more platform.") : qsTr("The flake has shells for %1 more platforms.").arg(page.view.otherPlatforms)
        }

        Item {
            id: emptyArea

            Layout.fillWidth: true
            visible: page.view.shells.length === 0 && !page.unread && page.view.error.length === 0
            implicitHeight: Math.max(placeholder.implicitHeight, page.flickable.height - page.topPadding - page.bottomPadding - emptyArea.y)

            ShellsPlaceholder {
                id: placeholder

                objectName: "shellsPlaceholder"
                anchors.centerIn: parent
                width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
                reading: page.view.reading
                hasFolder: page.hasFolder
                usable: page.usable
                canStart: page.canStart
                canForget: page.canForget

                onAddRequested: picker.open()
                onNewRequested: newSheet.show()
                onForgetRequested: page.devShells.forget(page.view.folder)
            }
        }
    }
}
