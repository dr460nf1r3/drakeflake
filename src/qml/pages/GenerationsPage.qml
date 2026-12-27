pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "generations"

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var system: page.app.systemModel
    readonly property var modes: page.system.capabilities.generation_modes
    readonly property var generationsModel: page.app.generationsModel
    readonly property var generations: page.generationsModel.generations
    readonly property alias switchSheet: switchSheet
    readonly property alias deleteSheet: deleteSheet
    readonly property alias specialisationSheet: variantSheet
    readonly property bool canSpecialise: page.system.capabilities.specialisations && page.modes.includes("test")
    readonly property bool wholeSystem: page.system.capabilities.whole_system !== false
    readonly property bool loading: page.generationsModel.generations_loading
    // The tray asked for this one, and the list may still be read.
    property var wanted: null

    function reload(): void {
        page.generationsModel.load_generations();
    }

    function act(id: int, action: string): void {
        page.system.generation_action(id, action);
        page.app.showSection("log");
    }

    function askSpecialisation(name: string): void {
        page.wanted = name;
        page.reload();
    }

    function openWanted(): void {
        if (page.wanted === null || page.loading)
            return;

        const name = page.wanted;
        page.wanted = null;
        const generation = page.generations.find(entry => entry.running);

        if (generation && (name === "" || generation.specialisations.includes(name)))
            variantSheet.show(generation, name);
        else
            page.app.showPassiveNotification(qsTr("The running system cannot switch to %1.").arg(name.length > 0 ? name : qsTr("Normal")));
    }

    title: qsTr("Generations")

    actions: [
        Kirigami.Action {
            objectName: "packageHistory"
            text: qsTr("Find a Package…")
            icon.name: "search"
            tooltip: qsTr("When a package changed its version")
            enabled: page.generations.length > 0

            onTriggered: Helpers.push(page.app.pageStack, page.app.createPage(historyPage, {}))
        },
        Kirigami.Action {
            text: qsTr("Refresh")
            icon.name: "view-refresh"
            displayHint: Kirigami.DisplayHint.IconOnly
            enabled: !page.generationsModel.generations_loading
            tooltip: qsTr("Read the generations again")

            onTriggered: page.reload()
        }
    ]

    onLoadingChanged: page.openWanted()

    PageLoad {
        owner: page
        running: page.system.running

        onLoad: page.reload()
    }

    SwitchSheet {
        id: switchSheet

        busy: page.system.running
        wholeSystem: page.wholeSystem

        onChosen: (id, action) => page.act(id, action)
    }

    SpecialisationSheet {
        id: variantSheet

        busy: page.system.running

        onConfirmed: (id, action) => page.act(id, action)
    }

    DeleteSheet {
        id: deleteSheet

        busy: page.system.running
        wholeSystem: page.wholeSystem

        onConfirmed: id => page.act(id, "delete")
    }

    Component {
        id: historyPage

        PackageHistoryPage {
            app: page.app
        }
    }

    ListView {
        id: list

        model: page.generations

        header: ListHeader {
            Controls.Label {
                Layout.fillWidth: true
                padding: Kirigami.Units.largeSpacing
                wrapMode: Text.Wrap
                opacity: 0.75
                text: !page.wholeSystem ? qsTr("Every switch to a changed home creates a generation. “Switch To…” goes back to an older one, “Compare” lists what differs from the home that is in use. Generations of the system are not listed here.") : qsTr("Every rebuild creates a generation. “Test…” runs one until the next reboot, “Boot…” makes it the default from the next boot on, “Switch To…” does both now. “Compare” lists what differs from the running system.")
            }

            RescueMessage {
                Layout.fillWidth: true
                Layout.margins: Kirigami.Units.smallSpacing
                app: page.app
                owner: page
            }

            InlineMessage {
                objectName: "otherHost"
                Layout.fillWidth: true
                Layout.margins: Kirigami.Units.smallSpacing
                visible: page.generations.length > 0 && page.generationsModel.running?.of_this_host === false
                type: Kirigami.MessageType.Information
                text: qsTr("These are the generations of this machine. The selected host %1 is another one.").arg(Helpers.escapeHtml(page.system.host))
            }

            InlineMessage {
                Layout.fillWidth: true
                Layout.margins: Kirigami.Units.smallSpacing
                visible: page.generations.length > 0 && !page.generations.some(generation => generation.running)
                type: Kirigami.MessageType.Information
                text: qsTr("The running system is not one of these generations, so the next boot starts the default one instead. This happens after “Test”, and when a switch stops with an error before it saves the generation. Switch again to keep the running system.")
            }
        }
        delegate: Controls.Control {
            id: row

            required property var modelData
            readonly property bool wide: row.width > Kirigami.Units.gridUnit * 50

            width: ListView.view.width
            padding: Kirigami.Units.largeSpacing

            background: Item {
                Kirigami.Separator {
                    anchors {
                        left: parent.left
                        right: parent.right
                        bottom: parent.bottom
                    }
                }
            }
            contentItem: GridLayout {
                columns: row.wide ? 2 : 1
                columnSpacing: Kirigami.Units.largeSpacing
                rowSpacing: Kirigami.Units.smallSpacing

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    Flow {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing

                        Controls.Label {
                            textFormat: Text.PlainText
                            text: qsTr("Generation %1").arg(row.modelData.id)
                            font.bold: true
                        }

                        Tag {
                            visible: row.modelData.running
                            text: !page.wholeSystem ? qsTr("in use") : row.modelData.running_specialisation ? qsTr("running (%1)").arg(row.modelData.running_specialisation) : qsTr("running")
                            tone: "positive"
                        }

                        Tag {
                            visible: row.modelData.current && page.wholeSystem
                            text: qsTr("default at boot")
                            tone: "info"
                        }

                        Tag {
                            visible: row.modelData.booted && !row.modelData.running
                            text: qsTr("booted")
                        }
                    }

                    Controls.Label {
                        Layout.fillWidth: true
                        opacity: 0.75
                        wrapMode: Text.Wrap
                        textFormat: Text.PlainText
                        text: [Helpers.formatDate(row.modelData.date), row.modelData.version, row.modelData.kernel].filter(part => part.length > 0).join(" · ")
                    }

                    Controls.Label {
                        Layout.fillWidth: true
                        visible: row.modelData.specialisations.length > 0
                        opacity: 0.75
                        font: Kirigami.Theme.smallFont
                        wrapMode: Text.Wrap
                        textFormat: Text.PlainText
                        text: qsTr("Specialisations: %1").arg(row.modelData.specialisations.join(", "))
                    }
                }

                Flow {
                    id: buttons

                    readonly property real oneLine: buttons.visibleChildren.reduce((sum, button) => sum + button.implicitWidth + buttons.spacing, 0)

                    Layout.fillWidth: !row.wide
                    Layout.preferredWidth: row.wide ? Math.ceil(buttons.oneLine) : -1
                    spacing: Kirigami.Units.smallSpacing

                    LabelButton {
                        objectName: "switchSpecialisation"
                        text: qsTr("Switch Specialisation…")
                        icon.name: "system-switch-user"
                        enabled: !page.system.running
                        visible: row.modelData.running && page.canSpecialise && row.modelData.specialisations.length > 0

                        onClicked: variantSheet.show(row.modelData, row.modelData.running_specialisation || "")
                    }

                    RowButton {
                        objectName: "switchTo"
                        text: qsTr("Switch To…")
                        tight: !row.wide
                        icon.name: "system-switch-user"
                        enabled: !page.system.running && !row.modelData.running
                        visible: !row.modelData.running && page.modes.includes("switch")

                        onClicked: switchSheet.show(row.modelData, "switch")
                    }

                    RowButton {
                        id: bootButton

                        text: qsTr("Boot…")
                        Controls.ToolTip.visible: bootButton.hovered || bootButton.visualFocus
                        Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                        Controls.ToolTip.text: qsTr("Make it the default from the next boot on")
                        tight: !row.wide
                        icon.name: "clock"
                        enabled: !page.system.running && !row.modelData.current
                        visible: !row.modelData.current && page.modes.includes("boot")

                        onClicked: switchSheet.show(row.modelData, "boot")
                    }

                    RowButton {
                        id: testButton

                        text: qsTr("Test…")
                        Controls.ToolTip.visible: testButton.hovered || testButton.visualFocus
                        Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                        Controls.ToolTip.text: qsTr("Run it now, until the next reboot")
                        tight: !row.wide
                        icon.name: "media-playback-start"
                        enabled: !page.system.running && !row.modelData.running
                        visible: !row.modelData.running && page.modes.includes("test")

                        onClicked: switchSheet.show(row.modelData, "test")
                    }

                    RowButton {
                        text: qsTr("Compare")
                        tight: !row.wide
                        icon.name: "vcs-diff"
                        enabled: !page.system.running && !row.modelData.running
                        visible: !row.modelData.running

                        onClicked: page.act(row.modelData.id, "compare")
                    }

                    LabelButton {
                        id: deleteButton

                        readonly property bool deletable: !row.modelData.running && !row.modelData.booted && !row.modelData.current

                        objectName: "deleteGeneration"
                        text: qsTr("Delete…")
                        display: Controls.AbstractButton.IconOnly
                        Controls.ToolTip.visible: deleteButton.hovered || deleteButton.visualFocus
                        Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                        Controls.ToolTip.text: deleteButton.text
                        icon.name: "edit-delete"
                        enabled: !page.system.running && deleteButton.deletable
                        visible: row.wide || deleteButton.deletable
                        // Its place stays, so the other buttons line up.
                        opacity: deleteButton.deletable ? 1 : 0

                        onClicked: deleteSheet.show(row.modelData)
                    }
                }
            }
        }

        LoadingMessage {
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count === 0
            busy: page.generationsModel.generations_loading
            icon.name: busy ? "" : "view-history"
            text: page.generationsModel.generations_loading ? qsTr("Reading generations…") : page.wholeSystem ? qsTr("No system generations found") : qsTr("No generations found")
            explanation: page.generationsModel.generations_loading ? "" : page.wholeSystem ? qsTr("They are read from /nix/var/nix/profiles.") : qsTr("Home Manager creates the first one when you switch to this home.")
        }
    }
}
