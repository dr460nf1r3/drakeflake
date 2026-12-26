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
import "packages/places.js" as Places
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
    readonly property bool canRebuild: page.can.rebuild.includes("switch")
    property string actionError: ""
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

    actions: [
        Kirigami.Action {
            text: qsTr("Preview File")
            icon.name: "document-preview"
            enabled: page.changes.ready

            onTriggered: page.app.showPreview("")
        },
        ImpactAction {
            app: page.app
        },
        Kirigami.Action {
            text: qsTr("Apply")
            icon.name: "dialog-ok-apply"
            enabled: page.canApply
            visible: page.can.apply.includes("switch")
            tooltip: qsTr("Save the generated file and switch to the new configuration")

            onTriggered: page.app.startApply("switch")
        },
        Kirigami.Action {
            objectName: "reviewApplyAction"
            text: qsTr("Review and Apply…")
            icon.name: "document-preview-archive"
            enabled: page.canApply
            visible: page.can.review.includes("switch")
            tooltip: qsTr("Show the generated file first, then save, build and ask before switching")

            onTriggered: page.app.showPreview("switch")
        },
        Kirigami.Action {
            objectName: "reviewBootAction"
            text: qsTr("Review and Apply on Next Boot…")
            icon.name: "system-reboot"
            enabled: page.canApply
            visible: page.can.review.includes("boot")
            displayHint: Kirigami.DisplayHint.AlwaysHide

            onTriggered: page.app.showPreview("boot")
        },
        Kirigami.Action {
            text: qsTr("Save Only")
            icon.name: "document-save"
            enabled: page.canApply
            displayHint: page.can.native ? Kirigami.DisplayHint.AlwaysHide : Kirigami.DisplayHint.NoPreference
            tooltip: qsTr("Write the generated file without rebuilding")

            onTriggered: page.app.startApply("save")
        },
        Kirigami.Action {
            text: qsTr("Save and Test Build")
            icon.name: "run-build"
            enabled: page.canApply
            visible: page.can.apply.includes("build")
            displayHint: Kirigami.DisplayHint.AlwaysHide
            tooltip: qsTr("Write the file and build the system without activating it")

            onTriggered: page.app.startApply("build")
        },
        Kirigami.Action {
            objectName: "tryVmAction"
            text: qsTr("Save and Try in a VM")
            icon.name: "computer"
            enabled: page.canApply
            visible: page.can.apply.includes("vm")
            displayHint: Kirigami.DisplayHint.AlwaysHide
            tooltip: qsTr("Write the file and start the system in a virtual machine with an empty disk")

            onTriggered: page.app.startApply("vm")
        },
        Kirigami.Action {
            text: qsTr("Apply Until Reboot (Test)")
            icon.name: "media-playback-start"
            enabled: page.canApply
            visible: page.can.apply.includes("test")
            displayHint: Kirigami.DisplayHint.AlwaysHide

            onTriggered: page.app.startApply("test")
        },
        Kirigami.Action {
            objectName: "guardAction"
            text: qsTr("Apply with a Safety Timer")
            icon.name: "chronometer"
            enabled: page.canApply
            visible: page.can.apply.includes("guard")
            displayHint: Kirigami.DisplayHint.AlwaysHide
            tooltip: qsTr("Switch to the new configuration, and go back unless you confirm within two minutes")

            onTriggered: page.app.startApply("guard")
        },
        Kirigami.Action {
            text: qsTr("Apply on Next Boot")
            icon.name: "system-reboot"
            enabled: page.canApply
            visible: page.can.apply.includes("boot")
            displayHint: Kirigami.DisplayHint.AlwaysHide

            onTriggered: page.app.startApply("boot")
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

        Repeater {
            model: page.warnings

            delegate: Kirigami.InlineMessage {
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

        Kirigami.InlineMessage {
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

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.system.target_ready && !page.can.native
            type: Kirigami.MessageType.Information
            text: page.can.whole_system === false ? qsTr("This is the home of another user or for another platform. It can only be saved here. Build and switch to it as its user.") : page.system.kind === "darwin" ? qsTr("This is a nix-darwin host. On this Linux machine it can only be saved. Build and switch to it on the Mac.") : qsTr("This is a NixOS host. On this Mac it can only be saved. Build and switch to it on the NixOS machine.")
        }

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.changes.error.length > 0
            type: Kirigami.MessageType.Error
            text: Helpers.richText(page.changes.error)
        }

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.system.target_error.length > 0
            type: Kirigami.MessageType.Error
            text: Helpers.richText(page.system.target_error)

            actions: [
                Kirigami.Action {
                    text: qsTr("Settings")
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

        VanishedNotice {
            Layout.fillWidth: true
            app: page.app
        }

        Kirigami.InlineMessage {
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

        Kirigami.PlaceholderMessage {
            Layout.fillWidth: true
            visible: page.changes.count === 0
            icon.name: "dialog-ok-apply"
            text: qsTr("Nothing staged")
            explanation: page.canRebuild ? qsTr("Change options or add packages. They collect here until you apply them. You can still rebuild, for example after an update of the inputs.") : qsTr("Change options or add packages. They collect here until you apply them.")

            helpfulAction: Kirigami.Action {
                objectName: "rebuildAction"
                enabled: page.canRebuild && !page.system.running
                text: qsTr("Rebuild and Switch")
                icon.name: "run-build-install"

                onTriggered: {
                    page.actionError = page.system.rebuild("switch");

                    if (page.actionError.length === 0)
                        page.app.showSection("log");
                }
            }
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

        Kirigami.InlineMessage {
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

            delegate: RowLayout {
                id: entry

                required property var modelData

                Layout.fillWidth: true
                spacing: Kirigami.Units.largeSpacing

                Kirigami.Icon {
                    source: entry.modelData.kind === "package" ? "package" : "configure"
                    Layout.preferredWidth: Kirigami.Units.iconSizes.small
                    Layout.preferredHeight: Kirigami.Units.iconSizes.small
                }

                Controls.Label {
                    Layout.fillWidth: true
                    textFormat: Text.PlainText
                    text: entry.modelData.value.length === 0 ? Exceptions.nameOf(entry.modelData.kind, entry.modelData.name) : entry.modelData.kind === "customised" ? Helpers.fill(qsTr("%1 with %2"), entry.modelData.name, entry.modelData.value) : entry.modelData.kind === "package" ? qsTr("%1 from %2").arg(entry.modelData.name).arg(entry.modelData.value) : entry.modelData.name + " = " + entry.modelData.value
                    font.family: Kirigami.Theme.fixedWidthFont.family
                    elide: Text.ElideRight
                }

                Tag {
                    visible: entry.modelData.place.length > 0
                    text: Places.tagLabel(entry.modelData.place, false)
                    tone: "info"
                }

                ManagedActions {
                    app: page.app
                    setting: entry.modelData

                    onRemoveRequested: page.removeManaged(entry.modelData.kind, entry.modelData.name, entry.modelData.place)
                }
            }
        }
    }
}
