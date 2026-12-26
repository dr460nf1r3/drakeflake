pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../inputs"
import "templates.js" as Templates

// Starts a project, or shows the lines for a flake.nix, which belongs to the user.
Kirigami.Dialog {
    id: sheet

    required property var app
    readonly property var devShells: sheet.app.devShellsModel
    readonly property var view: sheet.devShells.view
    readonly property bool pastes: sheet.view.contents === "flake"
    readonly property var chosen: sheet.view.templates.find(entry => entry.name === sheet.template) ?? null
    readonly property bool hasEnvrc: typeof sheet.view.envrc === "string"
    property string template: "empty"
    property var packages: []

    signal reviewRequested(var choice)

    function show(): void {
        sheet.template = "empty";
        sheet.packages = [];
        gitBox.checked = sheet.view.contents === "empty";
        direnvBox.checked = false;
        search.reset();
        sheet.open();
    }

    function add(attr: string): void {
        if (!sheet.packages.includes(attr))
            sheet.packages = sheet.packages.concat([attr]);

        search.reset();
    }

    function review(): void {
        sheet.close();
        sheet.reviewRequested({
            template: sheet.template,
            packages: sheet.packages,
            repository: gitBox.visible && gitBox.checked,
            allow: direnvBox.visible && direnvBox.checked
        });
    }

    objectName: "newShellSheet"
    title: qsTr("New Dev Shell")
    preferredWidth: Kirigami.Units.gridUnit * 36
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    customFooterActions: [
        Kirigami.Action {
            objectName: "reviewShell"
            text: sheet.pastes ? qsTr("Open flake.nix") : qsTr("Review…")
            icon.name: sheet.pastes ? "document-edit" : "document-preview"
            tooltip: sheet.pastes ? qsTr("Open the file in your editor to paste the lines") : qsTr("Show the files before they are written")

            onTriggered: sheet.pastes ? sheet.app.optionModel.open_in_editor(Helpers.trimSlash(sheet.view.folder) + "/flake.nix", 1) : sheet.review()
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"

            onTriggered: sheet.close()
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        Controls.Label {
            Layout.fillWidth: true
            Layout.preferredWidth: Kirigami.Units.gridUnit * 34
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: sheet.pastes ? qsTr("This folder has a flake.nix already. Choose what the shell needs and paste the lines below into its outputs.") : Helpers.fill(qsTr("This writes a flake.nix with one shell to %1. The file is yours from then on."), sheet.view.folder)
        }

        FieldLabel {
            text: qsTr("Template")
        }

        FilterPicker {
            objectName: "shellTemplate"
            Layout.fillWidth: true
            options: sheet.view.templates.map(entry => ({
                        label: Templates.title(entry.name),
                        value: entry.name,
                        hint: entry.packages.join(", ")
                    }))
            currentValue: sheet.template
            purpose: qsTr("Template")

            onPicked: value => sheet.template = value
        }

        Controls.Label {
            objectName: "templatePackages"
            Layout.fillWidth: true
            visible: text.length > 0
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: sheet.chosen?.packages.join(", ") ?? ""
        }

        FieldLabel {
            text: qsTr("More packages")
        }

        PackageChips {
            objectName: "chosenPackages"
            Layout.fillWidth: true
            visible: sheet.packages.length > 0
            packages: sheet.packages

            onRemoveRequested: attr => sheet.packages = sheet.packages.filter(other => other !== attr)
        }

        ShellPackageSearch {
            id: search

            objectName: "shellSearch"
            Layout.fillWidth: true
            packages: sheet.app.packageModel

            onPicked: attr => sheet.add(attr)
        }

        Controls.CheckBox {
            id: gitBox

            objectName: "createRepository"
            visible: !sheet.pastes && !sheet.view.repository
            text: qsTr("Create a git repository")
        }

        Kirigami.InlineMessage {
            objectName: "noRepository"
            Layout.fillWidth: true
            visible: gitBox.visible && !gitBox.checked
            type: Kirigami.MessageType.Warning
            text: qsTr("Without git, Nix copies the whole folder to the store each time it reads the flake, with build output and any secret in it.")
        }

        Controls.CheckBox {
            id: direnvBox

            objectName: "allowDirenv"
            visible: !sheet.pastes && sheet.view.direnv && !sheet.hasEnvrc
            text: qsTr("Let direnv load the shell when you enter the folder")
        }

        Controls.Label {
            objectName: "envrcNote"
            Layout.fillWidth: true
            visible: !sheet.pastes && !direnvBox.visible
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: sheet.hasEnvrc ? qsTr("The folder has an .envrc already. It is neither changed nor allowed.") : qsTr("The .envrc is for direnv, which this computer does not have. The Actions page can turn it on.")
        }

        CodeBlock {
            objectName: "existingEnvrc"
            Layout.fillWidth: true
            visible: !sheet.pastes && sheet.hasEnvrc
            highlightNix: false
            text: sheet.view.envrc ?? ""
        }

        LinesToPaste {
            objectName: "shellLines"
            Layout.fillWidth: true
            visible: sheet.pastes
            app: sheet.app
            lines: sheet.pastes ? sheet.devShells.lines(sheet.template, sheet.packages) : ""
        }
    }
}
