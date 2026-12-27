pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "cleanup"
import "cleanup/keepers.js" as Keepers

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var system: page.app.systemModel
    readonly property bool wholeSystem: page.system.capabilities.whole_system !== false
    readonly property var generationsModel: page.app.generationsModel
    readonly property var info: page.generationsModel.cleanup_info
    readonly property bool reading: page.generationsModel.cleanup_loading && page.info.total === undefined
    readonly property real usedShare: Math.min(1, Math.max(0, ((page.info.total || 0) - (page.info.free || 0)) / (page.info.total || 1)))
    readonly property alias keepersSection: keepersSection
    readonly property alias previewSheet: previewSheet
    readonly property var preview: {
        void page.generationsModel.keepers;
        return page.generationsModel.cleanup_preview(keepBox.value, daysBox.value, shellsBox.checked);
    }

    function reload(): void {
        page.generationsModel.load_cleanup_info();
        page.generationsModel.load_keepers(false);
    }

    function cleanUp(): void {
        page.system.clean_up(keepBox.value, daysBox.value, shellsBox.checked, optimiseBox.checked);
        page.app.showSection("log");
    }

    title: qsTr("Cleanup")
    padding: Kirigami.Units.largeSpacing

    actions: Kirigami.Action {
        text: qsTr("Refresh")
        icon.name: "view-refresh"
        enabled: !page.generationsModel.keepers_loading
        displayHint: Kirigami.DisplayHint.IconOnly
        tooltip: qsTr("Read the disk, the generations and the store again")

        onTriggered: {
            page.generationsModel.load_cleanup_info();
            page.generationsModel.load_keepers(true);
        }
    }

    PageLoad {
        owner: page
        running: page.system.running
        basis: page.system.target_ready ? "ready" : ""

        onLoad: page.reload()
    }

    PreviewSheet {
        id: previewSheet

        preview: page.preview
        keep: keepBox.value
        nh: page.generationsModel.keepers?.nh ?? false
        reading: page.generationsModel.keepers_loading
        busy: page.system.running

        onConfirmed: page.cleanUp()
    }

    GridLayout {
        id: grid

        readonly property bool wide: grid.width >= Kirigami.Units.gridUnit * 34

        columns: grid.wide ? 2 : 1
        columnSpacing: Kirigami.Units.largeSpacing
        rowSpacing: Kirigami.Units.smallSpacing

        SectionHeading {
            Layout.columnSpan: grid.columns
            Layout.topMargin: 0
            text: qsTr("Disk")
        }

        FieldLabel {
            text: qsTr("Nix store:")
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            // Breeze's ProgressBar logs "Cannot read property 'top' of null" while it is resized.
            Rectangle {
                Layout.fillWidth: true
                Layout.maximumWidth: Kirigami.Units.gridUnit * 24
                Layout.preferredHeight: Kirigami.Units.smallSpacing * 2
                radius: height / 2
                color: Qt.alpha(Kirigami.Theme.textColor, 0.15)
                Accessible.role: Accessible.ProgressBar
                Accessible.name: qsTr("Nix store usage")
                Accessible.description: usageLabel.text

                Rectangle {
                    width: parent.width * page.usedShare
                    height: parent.height
                    radius: parent.radius
                    // highlightColor nearly vanishes against the macOS background.
                    color: Qt.alpha(Kirigami.Theme.textColor, 0.6)
                }
            }

            Controls.Label {
                id: usageLabel

                textFormat: Text.PlainText
                text: page.reading ? qsTr("Reading…") : qsTr("%1 free of %2 (%3% used)").arg(Helpers.gib(page.info.free)).arg(Helpers.gib(page.info.total)).arg(Math.round(page.usedShare * 100))
            }
        }

        FieldLabel {
            text: qsTr("Generations:")
        }

        Controls.Label {
            objectName: "cleanupGenerations"
            Layout.fillWidth: true
            textFormat: Text.PlainText
            text: {
                const count = page.info.generations || 0;

                if (page.reading)
                    return qsTr("Reading…");
                if (!page.wholeSystem)
                    return count === 1 ? qsTr("1 generation of your home") : qsTr("%1 generations of your home").arg(count);
                return count === 1 ? qsTr("1 system generation") : qsTr("%1 system generations").arg(count);
            }
        }

        SectionHeading {
            Layout.columnSpan: grid.columns
            text: qsTr("Clean Up")
        }

        FieldLabel {
            id: keepLabel

            Layout.fillWidth: !grid.wide
            wrapMode: Text.Wrap
            text: qsTr("Newest generations to keep:")
        }

        Controls.SpinBox {
            id: keepBox

            Accessible.name: keepLabel.text
            from: 1
            to: 100
            value: 5
        }

        FieldLabel {
            id: daysLabel

            Layout.fillWidth: !grid.wide
            wrapMode: Text.Wrap
            text: qsTr("Days of recent generations to keep:")
        }

        Controls.SpinBox {
            id: daysBox

            Accessible.name: daysLabel.text
            from: 0
            to: 365
            value: 7
        }

        Item {
            visible: grid.wide && shellsBox.visible
        }

        CheckBox {
            id: shellsBox

            // Only nh removes dev shells, and it cleans the whole system.
            Layout.fillWidth: true
            visible: page.wholeSystem
            objectName: "cleanupKeepShells"
            text: qsTr("Keep dev shells of direnv")
        }

        Item {
            visible: grid.wide && optimiseBox.visible
        }

        CheckBox {
            id: optimiseBox

            Layout.fillWidth: true
            visible: page.wholeSystem
            text: qsTr("Also deduplicate the store (slow, saves space)")
        }

        Item {
            visible: grid.wide
        }

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: !page.wholeSystem ? qsTr("Removes older generations of your home and your own profiles, then everything nothing uses any more. Generations of the system stay.") : qsTr("Removes older generations, then everything nothing uses any more. Old boot menu entries disappear with the next rebuild.")
        }

        FieldLabel {
            text: qsTr("Preview:")
        }

        Controls.Label {
            objectName: "cleanupSummary"
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: {
                if (page.preview)
                    return Keepers.summary(page.preview, Helpers.size(page.preview.freed));
                return page.generationsModel.keepers_loading ? qsTr("Reading the store…") : qsTr("Not available");
            }
        }

        Item {
            visible: grid.wide
        }

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            LabelButton {
                objectName: "cleanupStart"
                text: qsTr("Clean Up…")
                icon.name: "edit-clear-all"
                highlighted: true
                enabled: !page.system.running

                onClicked: previewSheet.open()
            }

            LabelButton {
                objectName: "cleanupTried"
                text: qsTr("Remove Tried Packages (%1)").arg(page.info.tried || 0)
                icon.name: "edit-delete"
                enabled: (page.info.tried || 0) > 0

                onClicked: {
                    page.generationsModel.remove_tried();
                    page.reload();
                    page.app.showSection("log");
                }
            }
        }

        KeepersSection {
            id: keepersSection

            Layout.columnSpan: grid.columns
            Layout.fillWidth: true
            generationsModel: page.generationsModel
        }
    }
}
