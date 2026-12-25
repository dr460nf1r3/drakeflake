pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Kirigami.Dialog {
    id: dialog

    required property var changes
    property var problem: null
    property bool every: false
    readonly property string name: dialog.problem?.name ?? ""
    readonly property var names: [dialog.name].concat(dialog.problem?.also ?? [])
    readonly property bool insecure: dialog.problem?.kind === "insecure"
    readonly property var byHand: dialog.problem?.byHand ?? null
    readonly property var vulnerabilities: dialog.problem?.vulnerabilities ?? []

    function show(problem: var): void {
        dialog.problem = problem;
        dialog.every = false;
        dialog.open();
    }

    function stage(): void {
        if (dialog.insecure)
            dialog.changes.stage_insecure(dialog.name);
        else
            for (const name of dialog.every ? ["*"] : dialog.names)
                dialog.changes.stage_unfree(name, dialog.problem.mergeable);

        dialog.close();
    }

    function byHandText(): string {
        const files = dialog.byHand.files.join(", ");

        switch (dialog.byHand.cause) {
        case "pkgs":
            return files.length > 0 ? qsTr("Your flake creates its package set itself, so this setting in the generated file would stop the build. Add this where the package set is created. It is passed on in %1.").arg(files) : qsTr("Your flake creates its package set itself, so this setting in the generated file would stop the build. Add this where the package set is created.");
        case "defined":
            return qsTr("%1 already defines this setting, and nixpkgs keeps only one definition. Add this to the one there.").arg(files);
        default:
            return qsTr("Another file sets nixpkgs.config with a priority, so the generated file has no effect on it. Add this to the settings there.");
        }
    }

    objectName: "policyDialog"
    title: dialog.insecure ? qsTr("Allow an Insecure Package") : qsTr("Allow an Unfree Package")
    preferredWidth: Kirigami.Units.gridUnit * 34
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    customFooterActions: [
        // One action for both, because hiding one makes Kirigami build all buttons again, and Breeze logs an error for each.
        Kirigami.Action {
            text: dialog.byHand ? qsTr("Copy") : qsTr("Stage")
            icon.name: dialog.byHand ? "edit-copy" : "list-add"

            onTriggered: dialog.byHand ? clipboard.copyText(dialog.byHand.line) : dialog.stage()
        },
        Kirigami.Action {
            text: dialog.byHand === null ? qsTr("Cancel") : qsTr("Close")
            icon.name: "dialog-cancel"

            onTriggered: dialog.close()
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Controls.Label {
            Layout.fillWidth: true
            Layout.preferredWidth: Kirigami.Units.gridUnit * 34
            visible: !dialog.insecure
            wrapMode: Text.Wrap
            text: qsTr("An unfree package has a license that limits what you may do with it. nixpkgs builds one only when the configuration allows it. Some packages contain further unfree packages. The build then names the next one to allow.")
        }

        Kirigami.InlineMessage {
            objectName: "policyWarning"
            Layout.fillWidth: true
            visible: dialog.insecure
            type: Kirigami.MessageType.Warning
            text: Helpers.richText(qsTr("nixpkgs marks %1 as insecure, because its problems are known and not fixed. Allow it only when you need it and know the risk. The exception ends with the next version.").arg(dialog.name))
        }

        FieldLabel {
            visible: dialog.vulnerabilities.length > 0
            text: qsTr("Known vulnerabilities")
        }

        Controls.Label {
            objectName: "policyVulnerabilities"
            Layout.fillWidth: true
            visible: dialog.vulnerabilities.length > 0
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: dialog.vulnerabilities.map(text => "• " + text).join("\n")
        }

        FieldLabel {
            visible: choice.visible
            text: qsTr("Allow")
        }

        FilterPicker {
            id: choice

            objectName: "policyChoice"
            Layout.fillWidth: true
            visible: !dialog.insecure && dialog.byHand === null && dialog.problem?.every === true
            purpose: qsTr("Allow")
            currentValue: dialog.every
            options: [
                {
                    value: false,
                    label: qsTr("Only %1 (recommended)").arg(dialog.names.join(", "))
                },
                {
                    value: true,
                    label: qsTr("All unfree packages")
                }
            ]

            onPicked: value => dialog.every = value
        }

        Controls.Label {
            objectName: "policyByHand"
            Layout.fillWidth: true
            visible: dialog.byHand !== null
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: dialog.byHand ? dialog.byHandText() : ""
        }

        CodeBlock {
            objectName: "policyLine"
            Layout.fillWidth: true
            visible: dialog.byHand !== null
            text: dialog.byHand?.line ?? ""
        }

        Clipboard {
            id: clipboard
        }
    }
}
