pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "history"

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var system: page.app.systemModel
    readonly property var generationsModel: page.app.generationsModel
    readonly property var entries: page.generationsModel.history
    readonly property int shownChanges: 8
    readonly property bool hasCommits: !["none", "remote"].includes(page.generationsModel.git_status.state)

    function reload(): void {
        page.generationsModel.load_history();
        page.generationsModel.load_git();
    }

    function compare(saved: double): void {
        Helpers.push(page.app.pageStack, page.app.createPage(comparePage, {
            saved: saved
        }));
    }

    title: qsTr("History")

    actions: [
        Kirigami.Action {
            objectName: "compareCommits"
            text: qsTr("Compare Commits…")
            icon.name: "vcs-diff"
            visible: page.hasCommits
            tooltip: qsTr("Show which options two commits of the flake set differently")

            onTriggered: page.compare(0)
        },
        Kirigami.Action {
            text: qsTr("Refresh")
            icon.name: "view-refresh"
            displayHint: Kirigami.DisplayHint.IconOnly
            enabled: !page.generationsModel.history_loading
            tooltip: qsTr("Read the earlier settings and the git repository again")

            onTriggered: page.reload()
        }
    ]

    PageLoad {
        owner: page
        targetReady: page.system.target_ready
        running: page.system.running
        basis: page.system.managed_path

        onLoad: page.reload()
    }

    Component {
        id: comparePage

        ComparePage {
            app: page.app
        }
    }

    ListView {
        id: list

        model: page.entries

        header: ListHeader {
            GitCard {
                Layout.fillWidth: true
                Layout.margins: Kirigami.Units.largeSpacing
                Layout.bottomMargin: 0
                generations: page.generationsModel
                system: page.system
            }

            Controls.Label {
                Layout.fillWidth: true
                visible: list.count > 0
                padding: Kirigami.Units.largeSpacing
                wrapMode: Text.Wrap
                opacity: 0.75
                text: qsTr("Each save keeps the settings it replaced. Restoring writes them back (and keeps the current ones here). Rebuild afterwards to use them.")
            }

            // In the header, since the git card can fill a low window.
            LoadingMessage {
                objectName: "historyPlaceholder"
                Layout.fillWidth: true
                Layout.margins: Kirigami.Units.gridUnit * 2
                visible: list.count === 0
                busy: page.generationsModel.history_loading
                icon.name: busy ? "" : "view-history"
                text: page.generationsModel.history_loading ? qsTr("Reading earlier settings…") : qsTr("No earlier settings yet")
                explanation: page.generationsModel.history_loading ? "" : qsTr("Every save keeps the previous settings here.")
            }
        }
        delegate: Controls.Control {
            id: row

            required property var modelData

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
            contentItem: RowLayout {
                spacing: Kirigami.Units.largeSpacing

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    Controls.Label {
                        font.bold: true
                        textFormat: Text.PlainText
                        text: row.modelData.saved ? qsTr("Replaced %1").arg(Helpers.formatDate(row.modelData.saved)) : qsTr("Earlier settings")
                    }

                    Controls.Label {
                        opacity: 0.75
                        textFormat: Text.PlainText
                        text: qsTr("%1 · %2").arg(row.modelData.options === 1 ? qsTr("1 setting") : qsTr("%1 settings").arg(row.modelData.options)).arg(row.modelData.packages === 1 ? qsTr("1 package") : qsTr("%1 packages").arg(row.modelData.packages))
                    }

                    Controls.Label {
                        Layout.fillWidth: true
                        visible: row.modelData.changes.length === 0
                        opacity: 0.75
                        text: qsTr("Same as now")
                    }

                    Repeater {
                        model: row.modelData.changes.slice(0, page.shownChanges)

                        delegate: Controls.Label {
                            id: change

                            required property string modelData

                            Layout.fillWidth: true
                            font.family: Kirigami.Theme.fixedWidthFont.family
                            font.pointSize: Kirigami.Theme.smallFont.pointSize
                            wrapMode: Text.WrapAnywhere
                            textFormat: Text.PlainText
                            text: change.modelData
                        }
                    }

                    Controls.Label {
                        visible: row.modelData.changes.length > page.shownChanges
                        opacity: 0.75
                        font: Kirigami.Theme.smallFont
                        textFormat: Text.PlainText
                        text: qsTr("… and %1 more").arg(row.modelData.changes.length - page.shownChanges)
                    }
                }

                LabelButton {
                    objectName: "compareEntry"
                    visible: page.hasCommits && row.modelData.saved > 0
                    text: qsTr("Compare…")
                    icon.name: "vcs-diff"
                    Controls.ToolTip.visible: hovered
                    Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                    Controls.ToolTip.text: qsTr("Compare the whole configuration at that time with now")

                    onClicked: page.compare(row.modelData.saved)
                }

                LabelButton {
                    text: qsTr("Restore")
                    icon.name: "document-revert"
                    enabled: !page.system.running && row.modelData.changes.length > 0

                    onClicked: {
                        page.system.restore_history(row.modelData.file);
                        page.app.showSection("log");
                    }
                }
            }
        }
    }
}
