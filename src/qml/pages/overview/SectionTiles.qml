pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds
import "../../main/sections.js" as Sections

TileGrid {
    id: tiles

    required property var app
    readonly property bool generations: tiles.app.systemModel.target_ready && tiles.app.systemModel.capabilities.generations
    readonly property var running: tiles.generations ? tiles.app.generationsModel.generations.find(generation => generation.running) || null : null
    readonly property int updates: tiles.app.inputsModel.inputs.filter(input => input.check && input.check.state === "available").length
    readonly property int staged: tiles.app.changeModel.count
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
    readonly property var functions: tiles.app.functionModel
    readonly property string functionsNote: {
        switch (tiles.functions.state) {
        case Kinds.functionsReady:
            return qsTr("%1 Nix functions").arg(Helpers.count(tiles.functions.size));
        case Kinds.functionsMissing:
        case Kinds.functionsError:
            return qsTr("Index not available");
        default:
            return qsTr("Reading the index…");
        }
    }
    readonly property var upgrade: tiles.app.upgradeModel
    readonly property int mustChange: tiles.upgrade.basis === "newest" ? tiles.upgrade.rows.filter(row => row.blocks).length : 0
    readonly property string upgradeNote: {
        if (tiles.upgrade.checking)
            return qsTr("Checking…");
        if (tiles.upgrade.error !== "")
            return qsTr("Could not check");
        if (tiles.upgrade.basis !== "newest")
            return qsTr("Check newest inputs");
        if (tiles.mustChange > 0)
            return qsTr("%1 must change").arg(tiles.mustChange);
        return tiles.upgrade.rows.length > 0 ? qsTr("%1 should change").arg(tiles.upgrade.rows.length) : qsTr("Fits the newest inputs");
    }
    readonly property var pulls: tiles.app.pullsModel
    // Only the section list is the model, so a loading tick updates the labels and keeps the cards.
    readonly property var entries: [
        {
            section: "options",
            title: qsTr("Options")
        },
        {
            section: "home",
            title: qsTr("Home Manager")
        },
        {
            section: "packages",
            title: qsTr("Packages")
        },
        {
            section: "recipes",
            title: qsTr("Recipes")
        },
        {
            section: "functions",
            title: qsTr("Functions")
        },
        {
            section: "generations",
            title: qsTr("Generations")
        },
        {
            section: "inputs",
            title: qsTr("Inputs")
        },
        {
            section: "upgrade",
            title: qsTr("Upgrade Assistant")
        },
        {
            section: "pulls",
            title: qsTr("Pull Requests")
        },
        {
            section: "changes",
            title: qsTr("Changes")
        },
        {
            section: "actions",
            title: qsTr("Actions")
        },
        {
            section: "cleanup",
            title: qsTr("Cleanup")
        },
        {
            section: "docs",
            title: qsTr("Documentation")
        }
    ].filter(entry => (tiles.generations || entry.section !== "generations") && Sections.offered(entry.section, tiles.app.macos, tiles.app.systemModel.capabilities.whole_system))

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
        case "functions":
            return tiles.functionsNote;
        case "generations":
            return tiles.running ? (tiles.app.systemModel.capabilities.whole_system === false ? qsTr("Generation %1 is in use") : qsTr("Generation %1 is running")).arg(tiles.running.id) : "";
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
        case "docs":
            return qsTr("How everything works");
        case "changes":
            return tiles.staged > 0 ? qsTr("%1 staged").arg(tiles.staged) : qsTr("Nothing staged");
        case "actions":
            return tiles.app.systemModel.capabilities.images ? qsTr("Images, VM, recommendations") : qsTr("Recommendations");
        case "cleanup":
            return qsTr("Free disk space");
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
            return tiles.staged > 0;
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
        case "functions":
            return tiles.functions.state === Kinds.functionsLoading;
        default:
            return false;
        }
    }

    Repeater {
        model: tiles.entries

        delegate: Tile {
            id: tile

            required property var modelData

            Accessible.name: tile.modelData.title

            // Own background: the vibrancy look must not depend on the inner items of Kirigami's card background.
            background: Kirigami.ShadowedRectangle {
                id: tileBackground

                readonly property color baseColor: tiles.app.vibrancy ? Qt.alpha(Kirigami.Theme.textColor, 0.07) : Kirigami.Theme.backgroundColor

                color: tile.down ? Kirigami.ColorUtils.tintWithAlpha(tileBackground.baseColor, Kirigami.Theme.highlightColor, 0.3) : tile.hovered ? Kirigami.ColorUtils.tintWithAlpha(tileBackground.baseColor, Kirigami.Theme.highlightColor, 0.1) : tileBackground.baseColor
                radius: Kirigami.Units.cornerRadius
                border.width: 1
                border.color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, Kirigami.Theme.frameContrast)

                shadow {
                    size: tiles.app.vibrancy ? 0 : Kirigami.Units.gridUnit
                    color: Qt.rgba(0, 0, 0, 0.05)
                    yOffset: 2
                }
            }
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
                        visible: tiles.busyFor(tile.modelData.section)
                        running: visible
                    }

                    Controls.Label {
                        Layout.fillWidth: true
                        text: tiles.noteFor(tile.modelData.section)
                        textFormat: Text.PlainText
                        elide: Text.ElideRight
                        color: tiles.accentFor(tile.modelData.section) ? Kirigami.Theme.linkColor : Kirigami.Theme.textColor
                        opacity: tiles.accentFor(tile.modelData.section) ? 1 : 0.75
                        font.weight: tiles.accentFor(tile.modelData.section) ? Font.DemiBold : Font.Normal
                    }
                }
            }

            onClicked: tiles.open(tile.modelData.section)
        }
    }
}
