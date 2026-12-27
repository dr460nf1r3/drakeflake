pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds
import "../../main/sections.js" as Sections

ColumnLayout {
    id: tiles

    required property var app
    readonly property bool generations: tiles.app.systemModel.target_ready && tiles.app.systemModel.capabilities.generations
    readonly property var running: tiles.generations ? tiles.app.generationsModel.running : null
    readonly property int updates: tiles.app.inputsModel.inputs.filter(input => input.check && input.check.state === "available").length
    readonly property int staged: tiles.app.changeModel.count
    readonly property bool unapplied: tiles.app.systemModel.unapplied.length > 0
    readonly property bool hasTarget: tiles.app.systemModel.target_error === ""
    readonly property var options: tiles.app.optionModel
    readonly property var packages: tiles.app.packageModel
    readonly property bool optionsLoading: tiles.hasTarget && tiles.options.size === 0 && tiles.options.error === ""
    readonly property string homeState: tiles.app.systemModel.home_state
    readonly property bool homeFailed: tiles.app.homeModel.error !== ""
    readonly property bool homeBusy: tiles.hasTarget && (tiles.homeState === "unknown" || (tiles.homeState === "available" && tiles.app.homeModel.size === 0 && !tiles.homeFailed))
    readonly property string homeNote: {
        if (tiles.homeState === "none")
            return qsTr("Not set up on this host");
        if (tiles.homeState === "error")
            return qsTr("Could not check");
        if (tiles.homeState === "unknown")
            return tiles.hasTarget ? qsTr("Checking…") : "";
        if (tiles.homeFailed)
            return qsTr("Could not load");
        return tiles.homeBusy ? qsTr("Loading %1…").arg(tiles.app.systemModel.home_user) : tiles.app.systemModel.home_user;
    }
    readonly property bool packagesLoading: tiles.hasTarget && tiles.packages.error === "" && tiles.packages.total === 0
    readonly property var upgrade: tiles.app.upgradeModel
    readonly property int mustChange: tiles.upgrade.basis === "newest" ? tiles.upgrade.rows.filter(row => row.blocks).length : 0
    readonly property string upgradeNote: {
        if (tiles.upgrade.checking)
            return qsTr("Checking…");
        if (tiles.upgrade.error !== "")
            return qsTr("Could not check");
        if (tiles.upgrade.basis !== "newest")
            return qsTr("Check with the newest inputs");
        if (tiles.mustChange > 0)
            return qsTr("%1 must change").arg(tiles.mustChange);
        return tiles.upgrade.rows.length > 0 ? qsTr("%1 should change").arg(tiles.upgrade.rows.length) : qsTr("Fits the newest inputs");
    }
    readonly property var pulls: tiles.app.pullsModel
    // Only what has a state to tell or starts most visits. The sidebar lists every section.
    readonly property var useful: ["changes", "options", "home", "packages", "recipes", "generations", "inputs", "upgrade", "pulls", "fleet"]
    // Only the section list is the model, so a loading tick updates the labels and keeps the cards.
    readonly property var entries: Sections.sidebar({
        macos: tiles.app.macos,
        wholeSystem: tiles.app.systemModel.capabilities.whole_system !== false,
        generations: tiles.generations,
        hive: tiles.app.fleetModel?.available === true
    }).filter(entry => tiles.useful.includes(entry.name))
    readonly property int widest: Math.max(1, Math.min(4, Math.floor(tiles.width / (Kirigami.Units.gridUnit * 11))))
    // One tile alone in the last row looks lost, so fewer columns are better.
    readonly property int perRow: [4, 3, 2].find(count => count <= tiles.widest && tiles.entries.length % count !== 1) ?? tiles.widest
    readonly property var rows: {
        const rows = [];

        for (let start = 0; start < tiles.entries.length; start += tiles.perRow)
            rows.push(tiles.entries.slice(start, start + tiles.perRow));
        return rows;
    }

    function open(section: string): void {
        tiles.app.showSection(section);

        if (section !== "upgrade")
            return;

        tiles.app.sectionPages.upgrade.pickedBasis = "newest";
        if (tiles.app.systemModel.target_ready && tiles.upgrade.basis !== "newest")
            tiles.upgrade.check("newest");
    }

    function noteFor(section: string): string {
        switch (section) {
        case "options":
            if (tiles.options.size === 0)
                return tiles.optionsLoading ? qsTr("Loading options…") : "";
            return !tiles.options.values_ready && tiles.options.values_error === "" ? qsTr("%1 options, reading values…").arg(Helpers.count(tiles.options.size)) : qsTr("%1 options").arg(Helpers.count(tiles.options.size));
        case "home":
            return tiles.homeNote;
        case "packages":
            return tiles.packages.installed_count > 0 ? qsTr("%1 installed").arg(Helpers.count(tiles.packages.installed_count)) : tiles.packagesLoading ? qsTr("Loading packages…") : "";
        case "recipes":
            return qsTr("Settings for a goal");
        case "generations":
            if (!tiles.running)
                return "";
            if (!tiles.running.of_this_host)
                return qsTr("Of this machine");
            if (tiles.running.id === null)
                return tiles.app.systemModel.capabilities.whole_system === false ? qsTr("None yet") : qsTr("None of them is running");
            return (tiles.app.systemModel.capabilities.whole_system === false ? qsTr("Generation %1 is in use") : qsTr("Generation %1 is running")).arg(tiles.running.id);
        case "inputs":
            if (tiles.updates > 0)
                return tiles.updates === 1 ? qsTr("1 update available") : qsTr("%1 updates available").arg(tiles.updates);
            if (tiles.app.inputsModel.inputs.length === 0)
                return "";
            return tiles.app.inputsModel.inputs.length === 1 ? qsTr("1 input") : qsTr("%1 inputs").arg(tiles.app.inputsModel.inputs.length);
        case "upgrade":
            return tiles.upgradeNote;
        case "pulls":
            if (tiles.pulls.waiting_count > 0)
                return qsTr("%1 ready to update").arg(tiles.pulls.waiting_count);
            return tiles.pulls.pulls.length > 0 ? qsTr("%1 tracked").arg(tiles.pulls.pulls.length) : qsTr("None tracked");
        case "changes":
            if (tiles.staged > 0)
                return qsTr("%1 staged").arg(tiles.staged);
            if (tiles.app.systemModel.unapplied === Kinds.appliedNextBoot)
                return qsTr("Starts with the next boot");
            if (tiles.app.systemModel.unapplied === Kinds.appliedUntilReboot)
                return qsTr("Active until the next boot");
            return tiles.unapplied ? qsTr("Saved, not applied") : qsTr("Nothing staged");
        case "fleet":
            return tiles.app.fleetModel.attention_count > 0 ? Helpers.nodesToCheck(tiles.app.fleetModel.attention_count) : qsTr("The hosts of your hive");
        default:
            return "";
        }
    }

    function accentFor(section: string): bool {
        switch (section) {
        case "inputs":
            return tiles.updates > 0;
        case "upgrade":
            return tiles.mustChange > 0;
        case "pulls":
            return tiles.pulls.waiting_count > 0;
        case "changes":
            return tiles.staged > 0 || tiles.unapplied;
        default:
            return false;
        }
    }

    function busyFor(section: string): bool {
        switch (section) {
        case "options":
            return tiles.optionsLoading || (tiles.options.size > 0 && !tiles.options.values_ready && tiles.options.values_error === "");
        case "home":
            return tiles.homeBusy;
        case "upgrade":
            return tiles.upgrade.checking;
        case "packages":
            return tiles.packagesLoading;
        default:
            return false;
        }
    }

    objectName: "sectionTiles"
    spacing: Kirigami.Units.largeSpacing

    Repeater {
        model: tiles.rows

        delegate: RowLayout {
            id: row

            required property var modelData

            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing
            uniformCellSizes: true

            Repeater {
                model: row.modelData

                delegate: Tile {
                    id: tile

                    required property var modelData
                    readonly property string note: tiles.noteFor(tile.modelData.name) || (tiles.hasTarget ? "" : qsTr("Not loaded"))

                    Layout.fillHeight: true
                    Accessible.name: tile.modelData.title

                    contentItem: ColumnLayout {
                        spacing: Kirigami.Units.smallSpacing

                        Kirigami.Heading {
                            Layout.fillWidth: true
                            level: 4
                            text: tile.modelData.title
                            elide: Text.ElideRight
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing

                            Controls.BusyIndicator {
                                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                                Layout.preferredHeight: Kirigami.Units.iconSizes.small
                                Layout.alignment: Qt.AlignTop
                                visible: tiles.busyFor(tile.modelData.name)
                                running: visible
                            }

                            Controls.Label {
                                Layout.fillWidth: true
                                Layout.fillHeight: true
                                text: tile.note
                                textFormat: Text.PlainText
                                wrapMode: Text.Wrap
                                color: tiles.accentFor(tile.modelData.name) ? Kirigami.Theme.linkColor : Kirigami.Theme.textColor
                                opacity: tiles.accentFor(tile.modelData.name) ? 1 : 0.75
                                font.weight: tiles.accentFor(tile.modelData.name) ? Font.DemiBold : Font.Normal
                            }
                        }
                    }

                    onClicked: tiles.open(tile.modelData.name)
                }
            }

            // Keeps the tiles of a short last row as wide as the others.
            Repeater {
                model: row.modelData.length > 1 ? tiles.perRow - row.modelData.length : 0

                delegate: Item {
                    Layout.fillWidth: true
                }
            }
        }
    }
}
