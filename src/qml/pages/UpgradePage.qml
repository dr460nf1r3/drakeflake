pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "ownfiles/open.js" as OwnFiles
import "upgrade"

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var upgrade: page.app.upgradeModel
    readonly property var changes: page.app.changeModel
    readonly property bool targetReady: page.app.systemModel.target_ready
    readonly property string reported: page.upgrade.basis
    // A result of other inputs would look like the one of the chosen ones.
    readonly property bool checked: page.reported.length > 0 && page.reported === page.basis
    readonly property bool current: page.checked && page.basis === "current"
    readonly property var rows: page.checked ? page.upgrade.rows : []
    readonly property var newOptions: page.checked ? page.upgrade.new_options : []
    readonly property var renames: page.rows.filter(row => row.kind === "renamed")
    readonly property int newCount: page.newOptions.length
    readonly property string newOptionsNote: {
        switch (page.upgrade.new_options_state) {
        case "nothing-older":
            return qsTr("New options are listed after the next update of the inputs.");
        case "failed":
            return qsTr("The new options could not be read: %1").arg(page.upgrade.new_options_error);
        case "found":
            return page.newCount === 0 ? qsTr("No new options for what you use.") : "";
        default:
            return "";
        }
    }
    property string pickedBasis: "current"
    // Another target can lack the next release.
    readonly property string basis: page.bases.some(each => each.value === page.pickedBasis) ? page.pickedBasis : "current"
    property string message: ""
    readonly property var bases: {
        const bases = [
            {
                label: qsTr("Current inputs"),
                value: "current"
            },
            {
                label: qsTr("Newest inputs"),
                value: "newest"
            }
        ];

        if (page.upgrade.next_release.length > 0)
            bases.push({
                label: qsTr("Release %1").arg(page.upgrade.next_release),
                value: "release"
            });

        return bases;
    }

    function isGenerated(row: var): bool {
        void page.changes.revision;
        return page.current && page.changes.option_state(row.option) === "managed" && page.changes.option_state(row.to) === "";
    }

    function inMyFiles(row: var): bool {
        return page.current && row.kind === "renamed" && row.places.filter(place => place.local).length > (page.isGenerated(row) ? 1 : 0);
    }

    // Also names the generated file, whose settings are left out with a note.
    function renamings(rows: var): var {
        const listed = rows.map(row => row.places.filter(place => place.local).map(place => ({
                        from: row.option,
                        to: row.to,
                        file: place.file
                    })));
        return [].concat(...listed);
    }

    function openOption(name: string): void {
        Helpers.showOptionOf(page.app, name);
    }

    title: qsTr("Upgrade Assistant")

    actions: [
        Kirigami.Action {
            text: qsTr("Review Changes")
            icon.name: "document-edit"
            visible: page.changes.count > 0

            onTriggered: page.app.showSection("changes")
        },
        Kirigami.Action {
            id: checkAction

            objectName: "upgradeCheck"
            displayHint: Kirigami.DisplayHint.KeepVisible
            // The empty page offers the first check itself.
            visible: page.upgrade.checking || page.checked
            text: page.upgrade.checking ? qsTr("Cancel") : qsTr("Check for Changed Options")
            icon.name: page.upgrade.checking ? "process-stop" : "view-refresh"
            tooltip: page.upgrade.checking ? qsTr("Stop the check") : qsTr("Evaluate your system and look for renamed, removed and new options")

            onTriggered: {
                if (page.upgrade.checking)
                    page.upgrade.cancel();
                else
                    page.upgrade.check(page.basis);
            }
        },
        Kirigami.Action {
            text: qsTr("Rename All in My Files…")
            icon.name: "edit-rename"
            visible: page.renames.some(row => page.inMyFiles(row))
            enabled: !page.upgrade.checking

            onTriggered: OwnFiles.rename(page.app, page.renamings(page.renames))
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Controls.Label {
                text: qsTr("Check with:")
            }

            FilterPicker {
                objectName: "upgradeBasis"
                Layout.fillWidth: true
                Layout.maximumWidth: Kirigami.Units.gridUnit * 16
                enabled: !page.upgrade.checking
                options: page.bases
                currentValue: page.basis
                purpose: qsTr("Check with")

                onPicked: value => page.pickedBasis = value
            }
        }

        Controls.Label {
            objectName: "upgradeSummary"
            Layout.fillWidth: true
            visible: list.count + page.newCount > 0
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            wrapMode: Text.Wrap
            text: {
                const blocking = page.rows.filter(row => row.blocks).length;
                const other = page.rows.length - blocking;
                return qsTr("Must change: %1 · should change: %2 · new options: %3").arg(blocking, other, page.newCount);
            }
        }

        InlineMessage {
            objectName: "upgradeStopped"
            Layout.fillWidth: true
            visible: page.rows.some(row => row.kind === "unknown")
            type: Kirigami.MessageType.Warning
            text: qsTr("Nix stops at the first unknown option. Change it and check again, there can be more.")
        }

        InlineMessage {
            objectName: "upgradeError"
            Layout.fillWidth: true
            visible: page.message.length > 0
            type: Kirigami.MessageType.Error
            text: Helpers.richText(page.message)
        }
    }

    // The Overview starts a check of the newest inputs itself.
    onReportedChanged: {
        if (page.reported.length > 0)
            page.pickedBasis = page.reported;
    }
    onTargetReadyChanged: {
        if (!page.targetReady)
            page.message = "";
    }

    PageLoad {
        owner: page
        targetReady: page.targetReady

        onLoad: page.upgrade.load()
    }

    ListView {
        id: list

        objectName: "upgradeList"
        model: page.rows
        currentIndex: -1
        footer: list.count + page.newCount > 0 ? newOptionsFooter : null

        delegate: UpgradeRow {
            id: row

            generated: page.isGenerated(row.modelData)
            inMyFiles: page.inMyFiles(row.modelData)
            known: page.current

            onOptionRequested: page.openOption(row.modelData.to)
            onStageRequested: page.message = page.changes.stage_rename(row.modelData.option, row.modelData.to)
            onRenameRequested: OwnFiles.rename(page.app, page.renamings([row.modelData]))
            onPlaceRequested: (file, line) => page.app.optionModel.open_in_editor(file, line)
        }

        Component {
            id: newOptionsFooter

            ColumnLayout {
                width: list.width
                spacing: 0

                Kirigami.Heading {
                    Layout.fillWidth: true
                    Layout.margins: Kirigami.Units.largeSpacing
                    level: 2
                    text: qsTr("New Options")
                }

                Controls.Label {
                    objectName: "newOptionsNote"
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.largeSpacing
                    Layout.rightMargin: Kirigami.Units.largeSpacing
                    Layout.bottomMargin: Kirigami.Units.largeSpacing
                    visible: text.length > 0
                    textFormat: Text.PlainText
                    text: page.newOptionsNote
                    wrapMode: Text.Wrap
                }

                Repeater {
                    model: page.newOptions

                    delegate: NewOptionRow {
                        id: added

                        objectName: "newOptionRow"
                        Layout.fillWidth: true
                        known: page.current

                        onOptionRequested: page.openOption(added.modelData.option)
                    }
                }
            }
        }

        ClearSelection {
            view: list
        }

        LoadingMessage {
            objectName: "upgradePlaceholder"
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count + page.newCount === 0
            busy: page.upgrade.checking
            helpfulAction: page.upgrade.checking || page.checked ? null : checkAction
            icon.name: page.upgrade.checking ? "" : page.upgrade.error.length > 0 ? "data-error" : page.checked ? "dialog-ok-apply" : "arrow-up-double"
            text: {
                if (page.upgrade.checking)
                    return qsTr("Evaluating your system…");

                if (page.upgrade.error.length > 0)
                    return qsTr("The check failed");

                return page.checked ? qsTr("Nothing to change") : qsTr("Not checked yet");
            }
            explanation: {
                if (page.upgrade.checking)
                    return "";

                if (page.checked)
                    return Helpers.richText(page.newOptionsNote);

                if (page.upgrade.error.length > 0)
                    return Helpers.richText(page.upgrade.error);

                return qsTr("Finds options in your configuration that were renamed or removed, and new options for what you use. The check does not change your flake.");
            }
        }
    }
}
