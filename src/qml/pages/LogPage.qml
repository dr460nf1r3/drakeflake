pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import QtQuick.Templates as T
import org.kde.kirigami as Kirigami

import "../components"
import "../main/kinds.js" as Kinds
import "log"
import "log/results.js" as Results

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property bool cancelsOperation: page.system.running
    readonly property var system: page.app.systemModel
    readonly property var consoleModel: page.app.consoleModel
    readonly property var explanations: page.consoleModel.explanations
    readonly property bool running: page.system.running
    readonly property string operation: page.system.operation
    // The model forgets the operation when it ends.
    property string lastOperation: ""
    // The card already names those that failed during the run.
    readonly property var lateFailures: {
        const run = page.explanations.run;
        const named = run?.key === "unit-failed" ? run.names : [];
        return page.running ? [] : page.app.unitsModel.new_failures.filter(failure => !named.includes(failure.unit));
    }
    readonly property color textColor: page.app.consoleColors.loaded ? page.app.consoleColors.text : Kirigami.Theme.textColor
    readonly property int terminalColumns: Math.floor((list.width - scrollBar.width - Kirigami.Units.largeSpacing * 2) / metrics.advanceWidth("M")) - 1
    readonly property int terminalRows: Math.floor(list.height / (metrics.lineSpacing + Kirigami.Units.smallSpacing * 2)) - 1
    readonly property var rebuildModes: page.system.capabilities.rebuild
    readonly property bool updateRebuildOffered: page.system.lock_updated && (page.rebuildModes.includes("switch") || page.rebuildModes.includes("build"))

    function sendTerminalSize(): void {
        if (page.terminalColumns > 0 && page.terminalRows > 0)
            page.consoleModel.set_terminal_size(page.terminalColumns, page.terminalRows);
    }

    function resultText(): string {
        if (page.system.running)
            return qsTr("Working… output appears below.");
        if (page.system.last_result === Kinds.outcomeOk)
            return Results.finished(page.lastOperation, page.system.last_mode);
        if (page.system.last_result === Kinds.outcomeCancelled) {
            const stopped = Results.stopped(page.system.last_stop);
            return page.system.can_restore ? qsTr("%1 You can restore the previous file.").arg(stopped) : stopped;
        }
        return page.system.can_restore ? qsTr("Failed. Check the output below. You can restore the previous file.") : qsTr("Failed. Check the output below.");
    }

    title: qsTr("Console")
    // ScrollablePage turns this into the list's bottom margin, so a padding would leave room past the newest line.
    bottomPadding: 0
    // The list has its own bar, as the one of the page fades out and takes no colour of the console.
    verticalScrollBarPolicy: Controls.ScrollBar.AlwaysOff

    actions: [
        Kirigami.Action {
            text: qsTr("Cancel")
            icon.name: "process-stop"
            visible: page.system.running

            onTriggered: page.system.cancel()
        },
        Kirigami.Action {
            text: qsTr("Restore Previous File")
            icon.name: "document-revert"
            visible: page.system.can_restore
            tooltip: qsTr("Put the generated file back as it was before the failed apply")

            onTriggered: page.system.restore_backup()
        },
        Kirigami.Action {
            text: qsTr("Copy")
            icon.name: "edit-copy"
            enabled: page.consoleModel.line_count > 0
            displayHint: Kirigami.DisplayHint.IconOnly
            tooltip: qsTr("Copy the whole output")

            onTriggered: clipboard.copyText(page.consoleModel.log_text())
        },
        Kirigami.Action {
            text: qsTr("Clear")
            icon.name: "edit-clear-history"
            enabled: !page.system.running && page.consoleModel.line_count > 0
            displayHint: Kirigami.DisplayHint.IconOnly
            tooltip: qsTr("Clear the console")

            onTriggered: page.consoleModel.clear_log()
        }
    ]
    header: ColumnLayout {
        spacing: 0

        InlineMessage {
            objectName: "resultMessage"
            Layout.fillWidth: true
            position: Kirigami.InlineMessage.Position.Header
            visible: page.system.running || page.system.last_result.length > 0
            type: page.system.running ? Kirigami.MessageType.Information : page.system.last_result === Kinds.outcomeOk ? Kirigami.MessageType.Positive : page.system.last_result === Kinds.outcomeCancelled ? Kirigami.MessageType.Warning : Kirigami.MessageType.Error
            text: page.resultText()

            actions: [
                Kirigami.Action {
                    text: qsTr("Rebuild and Switch")
                    icon.name: "run-build-install"
                    visible: page.updateRebuildOffered && page.rebuildModes.includes("switch")

                    onTriggered: page.system.rebuild("switch")
                },
                Kirigami.Action {
                    text: qsTr("Build Only")
                    icon.name: "run-build"
                    visible: page.updateRebuildOffered && page.rebuildModes.includes("build")

                    onTriggered: page.system.rebuild("build")
                }
            ]
        }

        HomeConflicts {
            Layout.fillWidth: true
            conflicts: page.consoleModel.conflicts
            busy: page.system.running

            onRetryRequested: page.consoleModel.retry_with_backups()
        }

        ErrorExplanation {
            Layout.fillWidth: true
            app: page.app
            explained: page.running ? null : page.explanations.run ?? page.explanations.load
            trace: page.explanations.trace
        }

        InlineMessage {
            objectName: "lateFailures"
            Layout.fillWidth: true
            position: Kirigami.InlineMessage.Position.Header
            visible: page.lateFailures.length > 0
            type: Kirigami.MessageType.Warning
            text: qsTr("Services that fail since the switch: %1").arg(page.lateFailures.map(failure => failure.unit).join(", "))

            // The built-in close button writes `visible` and ends its binding.
            actions: [
                Kirigami.Action {
                    objectName: "showServices"
                    text: qsTr("Show Services")
                    icon.name: "view-process-system"

                    onTriggered: {
                        page.app.unitsModel.open(page.lateFailures[0].key);
                        page.app.showSection("services");
                    }
                },
                Kirigami.Action {
                    text: qsTr("Dismiss")
                    icon.name: "dialog-close"
                    displayHint: Kirigami.DisplayHint.IconOnly

                    onTriggered: page.app.unitsModel.forget_new_failures()
                }
            ]
        }
    }
    background: Rectangle {
        color: page.app.consoleColors.loaded ? page.app.consoleColors.background : Kirigami.Theme.backgroundColor
    }

    onOperationChanged: {
        if (page.operation.length > 0)
            page.lastOperation = page.operation;
    }
    onRunningChanged: {
        if (page.running) {
            list.following = true;
            list.stick();
        }
    }
    onTerminalColumnsChanged: page.sendTerminalSize()
    onTerminalRowsChanged: page.sendTerminalSize()

    FontMetrics {
        id: metrics

        font.family: Kirigami.Theme.fixedWidthFont.family
    }

    ListView {
        id: list

        // Whether the newest line stays in view while output arrives. Scrolling up ends it.
        property bool following: true
        property bool settling: false
        property real settledHeight: 0

        function settle(): void {
            if (list.settling)
                return;

            list.settling = true;
            Qt.callLater(list.stick);
        }

        function stick(): void {
            // A layout that moves the view would count as scrolling away from the newest line.
            list.settling = true;
            list.forceLayout();
            if (list.following)
                list.positionViewAtBeginning();
            list.settledHeight = list.height;
            list.settling = false;
        }

        model: page.consoleModel
        clip: true
        // Newest line at the bottom: the bottom is the anchor, so output printed above nom's live tree leaves it in place.
        verticalLayoutDirection: ListView.BottomToTop
        reuseItems: true

        Controls.ScrollBar.vertical: T.ScrollBar {
            id: scrollBar

            objectName: "consoleScrollBar"
            parent: list
            anchors.top: parent.top
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            implicitWidth: Kirigami.Units.gridUnit
            padding: Kirigami.Units.smallSpacing
            minimumSize: 0.05
            visible: scrollBar.size < 1

            contentItem: Rectangle {
                radius: width / 2
                color: page.textColor
                opacity: scrollBar.pressed ? 0.8 : scrollBar.hovered ? 0.6 : 0.4
            }
        }
        delegate: Item {
            id: entry

            required property string text
            required property string html
            required property string kind
            required property bool hidden

            width: ListView.view.width
            visible: !entry.hidden
            implicitHeight: entry.hidden ? 0 : line.implicitHeight + Kirigami.Units.smallSpacing * 2

            Rectangle {
                visible: entry.kind !== "plain"
                width: Math.round(Kirigami.Units.smallSpacing * 0.75)
                height: parent.height
                color: entry.kind === "command" ? Kirigami.Theme.linkColor : entry.kind === "error" ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.positiveTextColor
            }

            Controls.Label {
                id: line

                leftPadding: Kirigami.Units.largeSpacing
                rightPadding: Kirigami.Units.largeSpacing + scrollBar.width
                text: entry.html.length > 0 ? entry.html : entry.text
                textFormat: entry.html.length > 0 ? Text.RichText : Text.PlainText
                font.family: Kirigami.Theme.fixedWidthFont.family
                font.bold: entry.kind === "command"
                wrapMode: Text.WrapAnywhere
                // A symbol from another font, such as the pause of nom, would make its row higher.
                lineHeightMode: Text.FixedHeight
                lineHeight: Math.ceil(metrics.height)
                color: entry.kind === "error" ? Kirigami.Theme.negativeTextColor : entry.kind === "command" ? Kirigami.Theme.linkColor : page.textColor

                anchors {
                    left: parent.left
                    right: parent.right
                    verticalCenter: parent.verticalCenter
                }
            }
        }

        // New lines move the content too, which is no scrolling by the user.
        onContentYChanged: {
            // atYEnd lags behind a change of the height, the sum is off while line heights are estimates.
            // A new height moves the content before heightChanged arrives.
            if (!list.settling && list.height === list.settledHeight)
                list.following = list.atYEnd || list.contentY + list.height >= list.originY + list.contentHeight - 1;
        }
        onHeightChanged: list.settle()

        Connections {
            function onRowsAboutToBeInserted(): void {
                list.settle();
            }

            function onRowsAboutToBeRemoved(): void {
                list.settle();
            }

            function onDataChanged(): void {
                list.settle();
            }

            target: list.model
        }

        Kirigami.PlaceholderMessage {
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count === 0
            icon.name: "dialog-scripts"
            text: qsTr("No output yet")
            explanation: qsTr("Saving and rebuilding prints its progress here.")
        }
    }

    Clipboard {
        id: clipboard
    }
}
