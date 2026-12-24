pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "pins"
import "pins/sources.js" as Sources
import "pulls"

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var pullsModel: page.app.pullsModel
    readonly property var pulls: page.pullsModel.pulls
    readonly property var waiting: page.pulls.filter(pull => !pull.done)
    readonly property var done: page.pulls.filter(pull => pull.done)
    readonly property alias addSheet: addSheet
    readonly property alias pinSheet: pinSheet
    readonly property var changes: page.app.changeModel
    readonly property var pinned: {
        void page.changes.revision;
        return page.changes.source_list();
    }
    readonly property bool usable: page.pullsModel.inputs.length > 0
    readonly property bool limited: page.pullsModel.limited_until * 1000 > Date.now()
    readonly property var system: page.app.systemModel
    property string message: ""

    function switchBack(packages: var): void {
        page.message = packages.map(attr => page.changes.stage_package(attr, true)).filter(error => error.length > 0).join("\n");

        if (page.message.length === 0)
            page.app.showSection("changes");
    }

    title: qsTr("Pull Requests")
    padding: 0

    actions: [
        Kirigami.Action {
            text: qsTr("Add…")
            icon.name: "list-add"
            enabled: page.usable
            tooltip: qsTr("Track a pull request of nixpkgs or another GitHub input")

            onTriggered: addSheet.show()
        },
        Kirigami.Action {
            text: qsTr("Check Pull Requests")
            icon.name: "view-refresh"
            enabled: page.pulls.length > 0 && !page.pullsModel.checking
            tooltip: qsTr("Ask GitHub how far each pull request got")

            onTriggered: page.pullsModel.check()
        },
        Kirigami.Action {
            text: qsTr("Clear Done")
            icon.name: "edit-clear-all"
            visible: page.done.length > 0
            tooltip: qsTr("Stop tracking the pull requests that arrived")

            onTriggered: page.pullsModel.clear_done()
        }
    ]

    // The lock and the running system can change while another page is open.
    onVisibleChanged: {
        if (page.visible)
            page.pullsModel.load();
    }
    Component.onCompleted: page.pullsModel.load()

    AddPullSheet {
        id: addSheet

        pulls: page.pullsModel
    }

    PinSheet {
        id: pinSheet

        pins: page.app.pinsModel
        darwin: page.system.kind === "darwin"
        suggested: page.pullsModel.suggested

        onStaged: page.app.showSection("changes")
    }

    Clipboard {
        id: clipboard
    }

    Component {
        id: rowDelegate

        PullRow {
            id: row

            required property var modelData

            objectName: "pullRow"
            Layout.fillWidth: true
            pull: row.modelData
            busy: page.system.running
            canRebuild: page.system.capabilities.rebuild.length > 0
            packages: row.pull.repo.toLowerCase() === "nixos/nixpkgs" ? Sources.packagesFrom(page.pinned, "pull:" + row.pull.number) : []

            onUpdateRequested: page.message = page.system.update_lock([row.pull.input])
            onRebuildRequested: page.app.showSection("changes")
            onTakeRequested: {
                pinSheet.showPull(row.pull);
                page.pullsModel.suggest_packages(row.pull.number);
            }
            onSwitchRequested: page.switchBack(row.packages)
            onOpenRequested: page.app.openExternal(row.pull.url)
            onCopyRequested: clipboard.copyText(row.pull.url)
            onRemoveRequested: page.pullsModel.remove(row.pull.repo, row.pull.number)
        }
    }

    ColumnLayout {
        spacing: 0

        Kirigami.InlineMessage {
            objectName: "pullsLimit"
            Layout.fillWidth: true
            Layout.margins: Kirigami.Units.largeSpacing
            Layout.bottomMargin: Kirigami.Units.smallSpacing
            visible: page.limited
            type: Kirigami.MessageType.Warning
            text: qsTr("GitHub's request limit is reached. It answers again on %1. The list shows what was known before.").arg(Helpers.formatDate(page.pullsModel.limited_until))
        }

        Kirigami.InlineMessage {
            objectName: "pullsProblem"
            Layout.fillWidth: true
            Layout.margins: Kirigami.Units.largeSpacing
            Layout.bottomMargin: Kirigami.Units.smallSpacing
            visible: page.pullsModel.problem.length > 0 && !page.limited
            type: Kirigami.MessageType.Warning
            text: Helpers.richText(page.pullsModel.problem)

            // The built-in close button writes `visible` and ends its binding.
            actions: [
                Kirigami.Action {
                    text: qsTr("Dismiss")
                    icon.name: "dialog-close"
                    displayHint: Kirigami.DisplayHint.IconOnly

                    onTriggered: page.pullsModel.dismiss_problem()
                }
            ]
        }

        Kirigami.InlineMessage {
            objectName: "pullsMessage"
            Layout.fillWidth: true
            Layout.margins: Kirigami.Units.largeSpacing
            Layout.bottomMargin: Kirigami.Units.smallSpacing
            visible: page.message.length > 0
            type: Kirigami.MessageType.Warning
            text: Helpers.richText(page.message)

            actions: [
                Kirigami.Action {
                    text: qsTr("Dismiss")
                    icon.name: "dialog-close"
                    displayHint: Kirigami.DisplayHint.IconOnly

                    onTriggered: page.message = ""
                }
            ]
        }

        Repeater {
            model: page.waiting
            delegate: rowDelegate
        }

        SectionHeading {
            objectName: "pullsDoneHeading"
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
            visible: page.done.length > 0
            text: qsTr("Done")
        }

        Repeater {
            model: page.done
            delegate: rowDelegate
        }

        Kirigami.PlaceholderMessage {
            objectName: "pullsPlaceholder"
            Layout.fillWidth: true
            Layout.margins: Kirigami.Units.gridUnit * 2
            visible: page.pullsModel.loaded && page.pulls.length === 0
            icon.name: page.pullsModel.error.length > 0 ? "data-error" : "vcs-merge-request"
            text: page.pullsModel.error.length > 0 ? qsTr("Cannot read the flake inputs") : page.usable ? qsTr("No pull requests yet") : qsTr("No GitHub inputs")
            explanation: page.pullsModel.error.length > 0 ? Helpers.richText(page.pullsModel.error) : page.usable ? qsTr("Add one to see when it reaches your channel, your flake.lock and your system.") : qsTr("This flake has no input from GitHub, so there is nothing to track.")

            helpfulAction: Kirigami.Action {
                text: page.usable ? qsTr("Add…") : qsTr("Open Inputs")
                icon.name: page.usable ? "list-add" : "download"

                onTriggered: page.usable ? addSheet.show() : page.app.showSection("inputs")
            }
        }
    }
}
