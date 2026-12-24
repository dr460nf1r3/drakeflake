pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

ColumnLayout {
    id: section

    required property var app
    readonly property var pins: section.app.pinsModel
    readonly property var changes: section.app.changeModel
    readonly property bool working: ["check", "update"].includes(section.pins.job)
    readonly property string error: ["check", "update"].includes(section.pins.failed) ? section.pins.error : ""
    readonly property var sources: {
        void section.changes.revision;
        return section.changes.source_list();
    }

    function remove(source: var): void {
        for (const entry of source.packages)
            section.changes.stage_package(entry.name, false);

        for (const path of source.modules)
            section.changes.stage_module_removal(path);
    }

    visible: section.sources.length > 0
    spacing: 0

    RowLayout {
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.largeSpacing
        Layout.topMargin: Kirigami.Units.largeSpacing * 2
        spacing: Kirigami.Units.largeSpacing

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 0

            SectionHeading {
                Layout.topMargin: 0
                text: qsTr("Pinned by DrakeFlake")
            }

            Controls.Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                opacity: 0.75
                text: qsTr("These are not in flake.lock. The generated file names their revision, so only this list updates them.")
            }
        }

        LabelButton {
            objectName: "checkPins"
            text: qsTr("Check for Updates")
            icon.name: "view-refresh"
            enabled: section.pins.job.length === 0

            onClicked: section.pins.check()
        }
    }

    RowLayout {
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.largeSpacing
        Layout.topMargin: 0
        visible: section.working
        spacing: Kirigami.Units.largeSpacing

        Controls.BusyIndicator {
            Layout.preferredWidth: Kirigami.Units.iconSizes.small
            Layout.preferredHeight: Kirigami.Units.iconSizes.small
            running: section.working
        }

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: section.pins.job === "check" ? qsTr("Checking for updates…") : qsTr("Reading the new revision. This is a download of about 50 MB.")
        }

        LabelButton {
            text: qsTr("Cancel")
            icon.name: "process-stop"

            onClicked: section.pins.cancel()
        }
    }

    Kirigami.InlineMessage {
        objectName: "pinsMessage"
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.largeSpacing
        Layout.topMargin: 0
        visible: section.error.length > 0 || section.pins.current.length > 0
        type: section.error.length > 0 ? Kirigami.MessageType.Warning : Kirigami.MessageType.Information
        text: Helpers.richText(section.error.length > 0 ? section.error : qsTr("%1 has nothing newer.").arg(section.pins.current))

        // The built-in close button writes `visible` and ends its binding.
        actions: [
            Kirigami.Action {
                text: qsTr("Dismiss")
                icon.name: "dialog-close"
                displayHint: Kirigami.DisplayHint.IconOnly

                onTriggered: section.pins.dismiss()
            }
        ]
    }

    Repeater {
        model: section.sources

        delegate: PinnedSourceRow {
            id: row

            required property var modelData

            objectName: "pinnedSource"
            Layout.fillWidth: true
            source: row.modelData
            newest: section.pins.newest[row.modelData.key] ?? ""
            busy: section.pins.job.length > 0

            onUpdateRequested: section.pins.update(row.modelData.key)
            onRemoveRequested: section.remove(row.modelData)
            onLinkOpened: link => section.app.openExternal(link)
        }
    }
}
