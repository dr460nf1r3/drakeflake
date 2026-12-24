pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "status.js" as Status

// The title comes from a stranger, so every label is plain text.
Controls.Control {
    id: row

    required property var pull
    required property bool busy
    required property bool canRebuild
    // Packages the generated file takes from this pull request.
    property var packages: []
    readonly property bool inLock: Status.isReached(row.pull, "lock")
    readonly property bool canTake: row.pull.repo.toLowerCase() === "nixos/nixpkgs" && row.pull.state !== "closed" && !row.inLock
    readonly property bool waitsForRebuild: Status.waitsForRebuild(row.pull)

    signal updateRequested
    signal rebuildRequested
    signal openRequested
    signal copyRequested
    signal removeRequested
    signal takeRequested
    signal switchRequested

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

            Flow {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Controls.Label {
                    objectName: "pullNumber"
                    textFormat: Text.PlainText
                    text: row.pull.name + " #" + row.pull.number
                    font.family: Kirigami.Theme.fixedWidthFont.family
                    font.bold: true
                }

                Tag {
                    visible: row.pull.input !== row.pull.name
                    text: qsTr("input %1").arg(row.pull.input)
                }

                Tag {
                    objectName: "pullState"
                    text: row.pull.state === "merged" ? qsTr("merged") : row.pull.state === "closed" ? qsTr("closed") : qsTr("open")
                    tone: row.pull.state === "merged" ? "positive" : row.pull.state === "closed" ? "negative" : "info"
                }

                Tag {
                    objectName: "pullPackages"
                    visible: row.packages.length > 0
                    text: qsTr("used for %1").arg(row.packages.join(", "))
                    tone: "warning"
                }
            }

            Controls.Label {
                objectName: "pullTitle"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                text: row.pull.title
            }

            StepTrail {
                Layout.fillWidth: true
                visible: row.pull.steps.length > 0
                steps: row.pull.steps
            }

            Controls.Label {
                objectName: "pullStatus"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                opacity: row.pull.waits_for_update ? 1 : 0.75
                color: row.pull.waits_for_update ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.textColor
                text: Status.text(row.pull)
            }

            Controls.Label {
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                opacity: 0.75
                font: Kirigami.Theme.smallFont
                text: qsTr("Checked on %1").arg(Helpers.formatDate(row.pull.checked_at))
            }
        }

        LabelButton {
            id: switchButton

            objectName: "pullSwitch"
            visible: row.packages.length > 0 && row.inLock
            text: qsTr("Switch to the Normal Package")
            icon.name: "edit-undo"
            Controls.ToolTip.visible: switchButton.hovered || switchButton.visualFocus
            Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
            Controls.ToolTip.text: qsTr("Your nixpkgs has the change now. Stage the package without the pull request")

            onClicked: row.switchRequested()
        }

        LabelButton {
            objectName: "pullUpdate"
            visible: row.pull.waits_for_update
            text: qsTr("Update %1").arg(row.pull.input)
            icon.name: "system-upgrade"
            enabled: !row.busy

            onClicked: row.updateRequested()
        }

        LabelButton {
            objectName: "pullRebuild"
            visible: row.waitsForRebuild && row.canRebuild
            text: qsTr("Rebuild…")
            icon.name: "run-build"
            enabled: !row.busy

            onClicked: row.rebuildRequested()
        }

        IconButton {
            id: menuButton

            objectName: "pullMenu"
            Layout.alignment: Qt.AlignVCenter
            text: qsTr("Actions for %1 #%2").arg(row.pull.name).arg(row.pull.number)
            icon.name: "overflow-menu"

            onClicked: menu.popup(menuButton, 0, menuButton.height)

            Controls.Menu {
                id: menu

                Controls.MenuItem {
                    objectName: "pullTake"
                    text: qsTr("Use a Package From This…")
                    icon.name: "package"
                    enabled: row.canTake

                    onTriggered: row.takeRequested()
                }

                Controls.MenuItem {
                    objectName: "pullOpen"
                    text: qsTr("Open on GitHub")
                    icon.name: "internet-services"

                    onTriggered: row.openRequested()
                }

                Controls.MenuItem {
                    objectName: "pullCopy"
                    text: qsTr("Copy Link")
                    icon.name: "edit-copy"

                    onTriggered: row.copyRequested()
                }

                Controls.MenuItem {
                    objectName: "pullRemove"
                    text: qsTr("Stop Tracking")
                    icon.name: "list-remove"

                    onTriggered: row.removeRequested()
                }
            }
        }
    }
}
