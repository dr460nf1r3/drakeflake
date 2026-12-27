pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Kirigami.ScrollablePage {
    id: page

    required property var app
    // Seconds since the epoch, with the comparison started at once. The commit of that save has the same second, so the page starts with an older one.
    property double saved: 0
    property string pickedFrom: ""
    property string to: "now"
    // The last failure belongs to the commits that were compared.
    property bool repicked: false
    property bool started: false
    readonly property bool startable: page.saved > 0 && page.from.length > 0 && page.app.systemModel.target_ready && !page.generations.comparing
    readonly property var generations: page.app.generationsModel
    readonly property var revisions: page.generations.revisions
    readonly property var commits: page.revisions.commits
    readonly property string from: page.pickedFrom.length > 0 ? page.pickedFrom : page.startCommit(page.commits, page.saved)
    readonly property var choices: page.commits.map(commit => ({
                label: Helpers.shortRev(commit.hash) + " " + commit.subject,
                hint: Helpers.formatDate(commit.date),
                value: commit.hash
            }))
    readonly property var comparison: page.generations.comparison
    readonly property bool compared: !!page.comparison && page.comparison.from === page.from && page.comparison.to === page.to
    readonly property bool complete: page.compared && page.comparison.unread.length === 0 && page.comparison.skipped === 0
    readonly property var rows: page.compared ? page.comparison.rows : []

    function startCommit(commits: var, saved: double): string {
        if (commits.length === 0)
            return "";

        if (saved > 0)
            return (commits.find(commit => commit.date < saved) ?? commits[commits.length - 1]).hash;

        return commits[Math.min(1, commits.length - 1)].hash;
    }

    function countOf(kind: string): int {
        return page.rows.filter(row => row.kind === kind).length;
    }

    function start(): void {
        if (!page.startable || page.started)
            return;

        page.started = true;

        if (!page.compared)
            page.compare();
    }

    function compare(): void {
        page.repicked = false;
        page.generations.compare(page.from, page.to);
    }

    title: qsTr("Compare Commits")

    actions: [
        Kirigami.Action {
            objectName: "compareAction"
            text: page.generations.comparing ? qsTr("Cancel") : qsTr("Compare")
            icon.name: page.generations.comparing ? "process-stop" : "vcs-diff"
            enabled: page.generations.comparing || (page.from.length > 0 && page.from !== page.to)

            onTriggered: {
                if (page.generations.comparing)
                    page.generations.cancel_comparison();
                else
                    page.compare();
            }
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy

        GridLayout {
            Layout.fillWidth: true
            columns: 2
            columnSpacing: Kirigami.Units.largeSpacing
            rowSpacing: Kirigami.Units.smallSpacing
            enabled: page.commits.length > 0 && !page.generations.comparing

            Controls.Label {
                text: qsTr("From:")
            }

            FilterPicker {
                objectName: "compareFrom"
                Layout.fillWidth: true
                options: page.choices
                currentValue: page.from
                purpose: qsTr("From:")

                onPicked: value => {
                    page.pickedFrom = value;
                    page.repicked = true;
                }
            }

            Controls.Label {
                text: qsTr("To:")
            }

            FilterPicker {
                objectName: "compareTo"
                Layout.fillWidth: true
                options: [
                    {
                        label: qsTr("Now"),
                        hint: qsTr("With your uncommitted changes"),
                        value: "now"
                    }
                ].concat(page.choices)
                currentValue: page.to
                purpose: qsTr("To:")

                onPicked: value => {
                    page.to = value;
                    page.repicked = true;
                }
            }
        }

        Controls.Label {
            objectName: "compareSummary"
            Layout.fillWidth: true
            visible: page.rows.length > 0
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            wrapMode: Text.Wrap
            text: qsTr("Newly set: %1 · changed: %2 · no longer set: %3").arg(page.countOf("set")).arg(page.countOf("changed")).arg(page.countOf("unset"))
        }

        InlineMessage {
            objectName: "compareUnread"
            Layout.fillWidth: true
            visible: page.compared && page.comparison.unread.length > 0
            type: Kirigami.MessageType.Warning
            text: page.compared ? Helpers.richText(qsTr("Left out, because the Home Manager settings do not evaluate on one side: %1").arg(page.comparison.unread.join(", "))) : ""
        }

        InlineMessage {
            objectName: "compareSkipped"
            Layout.fillWidth: true
            visible: page.compared && page.comparison.skipped > 0
            type: Kirigami.MessageType.Warning
            text: page.compared && page.comparison.skipped === 1 ? qsTr("1 option is left out, because it does not evaluate on one side.") : qsTr("%1 options are left out, because they do not evaluate on one side.").arg(page.compared ? page.comparison.skipped : 0)
        }

        InlineMessage {
            objectName: "compareError"
            Layout.fillWidth: true
            visible: page.generations.comparison_error.length > 0 && !page.repicked
            type: Kirigami.MessageType.Error
            text: Helpers.richText(page.generations.comparison_error)
        }
    }

    // The answer comes while the commits are read, which a comparison would change.
    onStartableChanged: Qt.callLater(page.start)
    Component.onCompleted: page.start()

    PageLoad {
        owner: page
        targetReady: page.app.systemModel.target_ready
        running: page.app.systemModel.running

        onLoad: page.generations.load_revisions()
    }

    ListView {
        id: list

        objectName: "compareList"
        model: page.rows
        currentIndex: -1

        delegate: DifferenceRow {
            onOptionRequested: Helpers.showOptionOf(page.app, modelData.name)
        }

        ClearSelection {
            view: list
        }

        LoadingMessage {
            objectName: "compareHint"
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count === 0
            busy: page.generations.comparing || !page.revisions.known
            icon.name: busy ? "" : "vcs-diff"
            text: {
                if (page.generations.comparing)
                    return qsTr("Comparing the settings…");

                if (!page.revisions.known)
                    return qsTr("Reading the commits…");

                if (page.commits.length === 0)
                    return qsTr("No commits to compare");

                if (page.compared && !page.complete)
                    return qsTr("Every compared option has the same value");

                return page.compared ? qsTr("Every option has the same value") : qsTr("Nothing compared yet");
            }
            explanation: {
                if (!page.revisions.known)
                    return "";

                if (page.commits.length === 0)
                    return qsTr("The flake needs a git repository with at least one commit, and git must be able to read it.");

                return page.compared ? "" : qsTr("A commit is evaluated the first time you compare it. That takes about as long as loading your configuration.");
            }
        }
    }
}
