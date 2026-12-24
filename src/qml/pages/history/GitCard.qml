pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Kirigami.AbstractCard {
    id: card

    required property var generations
    required property var system
    readonly property var status: card.generations.git_status
    readonly property int shownCommits: 5
    readonly property bool working: card.system.running && ["git-fetch", "git-pull"].includes(card.system.operation)
    readonly property string relation: {
        const status = card.status;

        switch (status.state) {
        case "remote":
            return qsTr("The flake is not in a local folder, so there is nothing to fetch.");
        case "none":
            return qsTr("The flake is in no git repository.");
        case "error":
            return status.error;
        case "detached":
            return qsTr("No branch is checked out, so no remote branch belongs to it. Check out a branch in a terminal.");
        case "local":
            return qsTr("%1 follows no remote branch. Set one in a terminal with git branch --set-upstream-to.").arg(status.branch);
        case "unfetched":
            return Helpers.fill(qsTr("%1 follows %2, which was not fetched yet."), status.branch, status.upstream);
        case "same":
            return Helpers.fill(qsTr("%1 has every commit of %2."), status.branch, status.upstream);
        case "ahead":
            return status.ahead === 1 ? Helpers.fill(qsTr("%1 has 1 commit that %2 does not have."), status.branch, status.upstream) : Helpers.fill(qsTr("%1 has %3 commits that %2 does not have."), status.branch, status.upstream, status.ahead);
        case "behind":
            return status.behind === 1 ? qsTr("%1 has 1 commit that is not here yet.").arg(status.upstream) : Helpers.fill(qsTr("%1 has %2 commits that are not here yet."), status.upstream, status.behind);
        case "diverged":
            return Helpers.fill(qsTr("%1 and %2 have diverged: commits only here: %3, only on the remote: %4. Merge or rebase in a terminal."), status.branch, status.upstream, status.ahead, status.behind);
        default:
            return qsTr("Reading the git repository…");
        }
    }
    readonly property string details: {
        const status = card.status;

        if (status.branch === undefined)
            return "";

        const parts = [status.fetched > 0 ? qsTr("Last fetch: %1").arg(Helpers.formatDate(status.fetched)) : qsTr("Never fetched")];

        if (status.changed > 0)
            parts.push(status.changed === 1 ? qsTr("1 file with uncommitted changes") : qsTr("%1 files with uncommitted changes").arg(status.changed));
        if (status.folder.length > 0)
            parts.push(qsTr("The flake is the folder %1 of the repository").arg(status.folder));
        return parts.join(" · ");
    }

    contentItem: ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Kirigami.Heading {
                Layout.fillWidth: true
                level: 3
                text: qsTr("Git Remote")
            }

            LabelButton {
                objectName: "gitPull"
                visible: card.status.state === "behind"
                enabled: !card.system.running
                text: qsTr("Pull")
                icon.name: "download"
                Controls.ToolTip.visible: hovered
                Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                Controls.ToolTip.text: qsTr("Bring the listed commits here and load the flake again")

                onClicked: card.generations.pull_git()
            }

            LabelButton {
                objectName: "gitFetch"
                visible: (card.status.upstream || "").length > 0
                enabled: !card.system.running
                text: qsTr("Fetch")
                icon.name: "view-refresh"
                Controls.ToolTip.visible: hovered
                Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                Controls.ToolTip.text: qsTr("Ask the remote for new commits. No file of the flake changes.")

                onClicked: card.generations.fetch_git()
            }
        }

        Controls.Label {
            objectName: "gitRelation"
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
            text: card.relation
        }

        Controls.Label {
            objectName: "gitDetails"
            Layout.fillWidth: true
            visible: text.length > 0
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: card.details
        }

        Kirigami.InlineMessage {
            objectName: "gitWorking"
            Layout.fillWidth: true
            visible: card.working
            text: qsTr("Git is running in the Console. It can wait there for a passphrase or a touch of your security key.")
        }

        ErrorMessage {
            objectName: "gitProblem"
            Layout.fillWidth: true
            problem: card.generations.git_problem

            actions: Kirigami.Action {
                text: qsTr("Dismiss")
                icon.name: "dialog-close"

                onTriggered: card.generations.dismiss_git_problem()
            }
        }

        Repeater {
            model: (card.status.commits || []).slice(0, card.shownCommits)

            delegate: RowLayout {
                id: commit

                required property var modelData

                objectName: "gitCommit"
                Layout.fillWidth: true
                spacing: Kirigami.Units.largeSpacing

                Controls.Label {
                    font.family: Kirigami.Theme.fixedWidthFont.family
                    textFormat: Text.PlainText
                    text: commit.modelData.short
                }

                Controls.Label {
                    objectName: "gitSubject"
                    Layout.fillWidth: true
                    elide: Text.ElideRight
                    textFormat: Text.PlainText
                    text: commit.modelData.subject
                }

                Controls.Label {
                    opacity: 0.75
                    textFormat: Text.PlainText
                    text: Helpers.formatDate(commit.modelData.date)
                }
            }
        }

        Controls.Label {
            objectName: "gitMore"
            visible: (card.status.behind || 0) > card.shownCommits
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            text: qsTr("… and %1 more").arg((card.status.behind || 0) - card.shownCommits)
        }
    }
}
