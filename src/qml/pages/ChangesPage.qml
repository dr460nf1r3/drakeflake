pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "changes"
import "changes/drafts.js" as Drafts
import "changes/exceptions.js" as Exceptions
import "ownfiles"
import "customise"

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var changes: page.app.changeModel
    readonly property var system: page.app.systemModel
    readonly property var warnings: page.system.warnings
    readonly property var managed: {
        void page.changes.revision;

        return page.changes.managed_list();
    }
    readonly property bool checksClear: Helpers.checksClear(page.changes)
    readonly property bool canApply: Helpers.canApply(page.app)
    readonly property var can: page.system.capabilities
    property string actionError: ""
    readonly property var tourAnchors: ({
            preview: reviewAction
        })
    readonly property var drafts: page.app.drafts.all.slice().sort((first, second) => first.name.localeCompare(second.name))

    function applyPrimary(): void {
        if (!page.canApply)
            return;

        page.app.startApply("save");
    }

    function discardAll(): void {
        const count = page.changes.count;
        page.changes.clear();
        page.app.showPassiveNotification(count === 1 ? qsTr("1 change discarded") : qsTr("%1 changes discarded").arg(count), "long", qsTr("Undo"), () => page.changes.restore_cleared());
    }

    function removeManaged(kind: string, name: string, place: string): void {
        page.actionError = "";

        if (kind === "package")
            page.actionError = page.changes.stage_package_in(name, false, place);
        else if (kind === "module")
            page.changes.stage_module_removal(name);
        else if (Exceptions.isException(kind))
            page.changes.stage_allowance_removal(name);
        else if (kind === "customised")
            page.changes.stage_uncustomised(name);
        else if (kind === "flake-module")
            page.changes.stage_flake_module_removal(name);
        else
            page.changes.stage_reset_in(name, place);
    }

    title: qsTr("Changes")
    padding: Kirigami.Units.largeSpacing

    actions: [
        Kirigami.Action {
            id: reviewAction

            objectName: "reviewApplyAction"
            text: page.changes.count > 0 ? qsTr("Review and Apply…") : qsTr("Preview File")
            icon.name: page.changes.count > 0 ? "dialog-ok-apply" : "document-preview"
            enabled: page.changes.ready
            displayHint: Kirigami.DisplayHint.KeepVisible
            tooltip: qsTr("Show the generated files and choose how to apply them")

            onTriggered: page.app.showPreview()
        },
        ImpactAction {
            app: page.app
        },
        Kirigami.Action {
            text: qsTr("Discard All")
            icon.name: "edit-clear-all"
            enabled: page.changes.count > 0
            displayHint: Kirigami.DisplayHint.AlwaysHide

            onTriggered: page.discardAll()
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        OutcomeMessage {
            app: page.app
        }

        UnappliedMessage {
            Layout.fillWidth: true
            app: page.app
        }

        SaveOutcome {
            Layout.fillWidth: true
            app: page.app
        }

        Repeater {
            model: page.warnings

            delegate: InlineMessage {
                id: warning

                required property var modelData

                Layout.fillWidth: true
                visible: true
                type: Kirigami.MessageType.Warning
                text: Helpers.richText(warning.modelData.text)
                // Stable array identity: a fresh array per refresh would retrigger the toolbar menu incubation.
                actions: [trackAction]

                Kirigami.Action {
                    id: trackAction

                    visible: warning.modelData.id === "untracked"
                    text: qsTr("Track in Git")
                    icon.name: "vcs-normal"

                    onTriggered: page.system.track_in_git()
                }
            }
        }

        InlineMessage {
            Layout.fillWidth: true
            visible: !page.checksClear
            type: page.changes.checks_failed > 0 ? Kirigami.MessageType.Error : Kirigami.MessageType.Information
            text: {
                if (page.changes.checks_failed === 1)
                    return qsTr("1 staged value does not match its option type. Fix or unstage it to apply.");
                return page.changes.checks_failed > 0 ? qsTr("%1 staged values do not match their option types. Fix or unstage them to apply.").arg(page.changes.checks_failed) : qsTr("Checking staged values against your configuration's option types…");
            }
        }

        ErrorExplanation {
            Layout.fillWidth: true
            app: page.app
            explained: page.changes.failed_check
        }

        InlineMessage {
            Layout.fillWidth: true
            visible: page.system.target_ready && !page.can.native
            type: Kirigami.MessageType.Information
            text: page.can.whole_system === false ? qsTr("This is the home of another user or for another platform. It can only be saved here. Build and switch to it as its user.") : page.system.kind === "darwin" ? qsTr("This is a nix-darwin host. On this Linux machine it can only be saved. Build and switch to it on the Mac.") : qsTr("This is a NixOS host. On this Mac it can only be saved. Build and switch to it on the NixOS machine.")
        }

        InlineMessage {
            Layout.fillWidth: true
            visible: page.changes.error.length > 0
            type: Kirigami.MessageType.Error
            text: Helpers.richText(page.changes.error)
        }

        InlineMessage {
            Layout.fillWidth: true
            visible: page.system.target_error.length > 0
            type: Kirigami.MessageType.Error
            text: Helpers.richText(page.system.target_error)

            actions: [
                Kirigami.Action {
                    text: qsTr("Open Settings")
                    icon.name: "settings-configure"

                    onTriggered: page.app.showSettings("system")
                }
            ]
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.system.target_ready
            wrapMode: Text.WrapAnywhere
            opacity: 0.75
            textFormat: Text.PlainText
            text: qsTr("Target: %1#%2").arg(page.system.flake).arg(page.system.host) + (page.system.managed_path.length > 0 ? "\n" + qsTr("File: %1").arg(page.system.managed_path) : "")
        }

        CustomisedNotices {
            Layout.fillWidth: true
            app: page.app
        }

        InlineMessage {
            objectName: "draftsMessage"
            Layout.fillWidth: true
            visible: page.drafts.length > 0
            type: Kirigami.MessageType.Information
            text: Helpers.richText(qsTr("Typed but not staged, so an apply leaves it out: %1").arg(page.drafts.map(draft => Drafts.label(draft)).join(", ")))

            actions: Kirigami.Action {
                text: qsTr("Open %1").arg((page.drafts[0]?.name ?? "").split(".").pop())
                icon.name: "document-edit"

                onTriggered: Drafts.open(page.app, page.drafts[0])
            }
        }

        SectionHeading {
            text: page.changes.count > 0 ? qsTr("Pending Changes (%1)").arg(page.changes.count) : qsTr("Pending Changes")
        }

        NothingStaged {
            Layout.fillWidth: true
            Layout.maximumWidth: Kirigami.Units.gridUnit * 40
            Layout.alignment: Qt.AlignHCenter
            visible: page.changes.count === 0
            app: page.app

            onRefused: error => page.actionError = error
        }

        Repeater {
            model: page.changes

            delegate: StagedRow {
                id: staged

                onUnstageRequested: page.changes.unstage(staged.key)
                onOptionOpened: page.app.showOption(staged.name, null, staged.specialisation)
                onPackageOpened: page.app.showPackage(staged.name)
            }
        }

        SectionHeading {
            visible: page.managed.length > 0
            text: qsTr("Managed by DrakeFlake (%1)").arg(page.managed.length)
            term: "managed"
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.managed.length > 0
            wrapMode: Text.Wrap
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            text: qsTr("Already saved in the generated file. Removing an entry hands the setting back to the rest of your configuration.")
        }

        InlineMessage {
            Layout.fillWidth: true
            objectName: "managedRemoveError"
            visible: page.actionError.length > 0
            type: Kirigami.MessageType.Error
            text: Helpers.richText(page.actionError)

            // The built-in close button writes `visible` and ends its binding.
            actions: [
                Kirigami.Action {
                    text: qsTr("Dismiss")
                    icon.name: "dialog-close"
                    displayHint: Kirigami.DisplayHint.IconOnly

                    onTriggered: page.actionError = ""
                }
            ]
        }

        Repeater {
            model: page.managed

            delegate: ManagedRow {
                id: managedRow

                app: page.app

                onRemoveRequested: page.removeManaged(managedRow.modelData.kind, managedRow.modelData.name, managedRow.modelData.place)
            }
        }
    }
}
