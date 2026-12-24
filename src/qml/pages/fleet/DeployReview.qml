pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

import "checks.js" as Checks

// Lines and messages come from nix and colmena, so they stay plain text.
ColumnLayout {
    id: review

    // The fleet model's `review`.
    property var found: ({})
    // The commands the deploy runs now, to see when the review no longer fits them.
    property string command: ""
    readonly property bool running: review.found.running === true
    readonly property string outcome: review.found.outcome || ""
    readonly property bool stale: !review.running && review.outcome.length > 0 && review.found.command !== review.command

    function progressText(word: string): string {
        switch (word) {
        case "waiting":
            return qsTr("waiting");
        case "evaluating":
            return qsTr("evaluating");
        case "building":
            return qsTr("building");
        case "pushing":
            return qsTr("copying to the node");
        case "activating":
            return qsTr("asking which units change");
        case "done":
            return qsTr("built, reading the node");
        case "failed":
            return qsTr("build failed");
        default:
            return qsTr("not built");
        }
    }

    function reasonText(reason: string): string {
        switch (reason) {
        case "running_unknown":
            return qsTr("not comparable: the node did not answer, so its running system is unknown");
        case "running_elsewhere":
            return qsTr("not comparable: the system the node runs is not in the store of this machine");
        case "built_elsewhere":
            return qsTr("not comparable: the node builds its system itself, and the comparison on the node failed");
        case "built_missing":
            return qsTr("not comparable: the built system is not in the store of this machine");
        default:
            return qsTr("not comparable: nix store diff-closures failed");
        }
    }

    function resultText(node: var): string {
        switch (node.result) {
        case "":
            return review.progressText(node.progress || "");
        case "same":
            return qsTr("no change, the node already runs this system");
        case "small_changes":
            return qsTr("the system changes, but no package version does");
        case "changes":
            return node.lines.length === 1 ? qsTr("1 change") : qsTr("%1 changes").arg(node.lines.length);
        case "not_comparable":
            return review.reasonText(node.reason);
        case "build_failed":
            return qsTr("the build failed, so a deploy would fail too");
        default:
            return qsTr("not built, the review stopped before this node");
        }
    }

    visible: review.running || review.outcome.length > 0
    spacing: Kirigami.Units.smallSpacing

    Controls.Label {
        objectName: "deployReviewTitle"
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        font.bold: true
        text: review.running ? qsTr("Building the nodes to review the changes…") : qsTr("Changes of this deploy")
    }

    Kirigami.InlineMessage {
        objectName: "deployReviewStale"
        Layout.fillWidth: true
        visible: review.stale
        type: Kirigami.MessageType.Information
        text: qsTr("The nodes or options changed since this review. Review again to see what the deploy as it is now changes.")
    }

    Controls.Label {
        objectName: "deployReviewCancelled"
        Layout.fillWidth: true
        visible: review.outcome === "cancelled"
        wrapMode: Text.Wrap
        text: qsTr("The review was cancelled.")
    }

    Repeater {
        // Only the count, so a message of the fleet keeps the place in a long list of changes.
        model: (review.found.nodes || []).length

        delegate: ColumnLayout {
            id: entry

            required property int index
            readonly property var modelData: (review.found.nodes || [])[entry.index] || ({})
            readonly property var lines: entry.modelData.lines || []

            objectName: "deployReview_" + entry.modelData.name
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Controls.Label {
                objectName: "deployReviewResult"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                text: qsTr("%1: %2").arg(entry.modelData.name).arg(review.resultText(entry.modelData))
            }

            Controls.Label {
                objectName: "deployReviewDetail"
                Layout.fillWidth: true
                visible: text.length > 0
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                text: entry.modelData.detail || ""
                color: Kirigami.Theme.negativeTextColor
                font.family: Kirigami.Theme.fixedWidthFont.family
            }

            Repeater {
                model: Checks.lines(entry.modelData.checks)

                delegate: Controls.Label {
                    required property var modelData

                    objectName: "deployReviewCheck"
                    Layout.fillWidth: true
                    textFormat: Text.PlainText
                    wrapMode: Text.Wrap
                    text: modelData.text
                    color: modelData.tone === "negative" ? Kirigami.Theme.negativeTextColor : modelData.tone === "neutral" ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.textColor
                }
            }

            // A large upgrade lists hundreds of packages, so the lines scroll in their own area.
            Controls.ScrollView {
                id: linesView

                Layout.fillWidth: true
                Layout.preferredHeight: Math.min(linesBlock.implicitHeight, Kirigami.Units.gridUnit * 12)
                visible: entry.lines.length > 0
                contentWidth: linesView.availableWidth

                CodeBlock {
                    id: linesBlock

                    objectName: "deployReviewLines"
                    width: linesView.availableWidth
                    highlightNix: false
                    text: entry.lines.join("\n")
                }
            }

            Controls.Label {
                objectName: "deployReviewCut"
                Layout.fillWidth: true
                visible: entry.modelData.cut === true
                wrapMode: Text.Wrap
                color: Kirigami.Theme.neutralTextColor
                text: qsTr("Only the first %1 lines are shown.").arg(entry.lines.length)
            }
        }
    }
}
