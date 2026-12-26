pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../changes"
import "../history"
import "../review"

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property bool isRescue: true
    readonly property var system: page.app.systemModel
    readonly property var rescue: page.app.rescueModel
    readonly property var found: page.rescue.state
    readonly property int generation: page.found?.generation ?? 0
    readonly property int defaultGeneration: page.found?.default_generation ?? 0
    readonly property var saves: page.found?.saves ?? []
    readonly property var others: page.found?.others ?? []
    readonly property bool active: page.rescue.active
    readonly property bool working: page.system.running && ["undo-save", "generation"].includes(page.system.operation)
    // The list still holds the undone saves when the older generation is the default already.
    readonly property bool canUndo: page.active || !page.rescue.undone
    readonly property bool hasLast: page.canUndo && page.saves.some(save => save.in_default)
    readonly property bool hasMore: page.canUndo && page.saves.length > (page.hasLast ? 1 : 0)
    readonly property int shownCommits: 20
    property string message: ""

    function describe(generation: var): string {
        return generation ? [Helpers.formatDate(generation.date), generation.version, generation.kernel].filter(part => part && part.length > 0).join(" · ") : "";
    }

    function review(everything: bool): void {
        page.rescue.start_review(everything);
        Helpers.push(page.app.pageStack, page.app.createPage(reviewPage, {
            everything: everything
        }));
    }

    function rebuild(mode: string): void {
        page.message = page.system.rebuild(mode);

        if (page.message.length === 0)
            page.app.showSection("log");
    }

    title: qsTr("Older Generation Started")

    actions: [
        Kirigami.Action {
            objectName: "rescueKeep"
            text: qsTr("Keep Using %1").arg(page.generation)
            icon.name: "dialog-ok-apply"
            tooltip: qsTr("Make generation %1 the default from the next boot on").arg(page.generation)
            visible: page.active
            enabled: !page.system.running

            onTriggered: page.system.generation_action(page.generation, "boot")
        },
        Kirigami.Action {
            objectName: "rescueUndoLast"
            text: qsTr("Undo the Last Save…")
            icon.name: "edit-undo"
            visible: page.hasLast
            enabled: !page.system.running

            onTriggered: page.review(false)
        },
        Kirigami.Action {
            objectName: "rescueUndoAll"
            text: qsTr("Undo Everything Since %1…").arg(page.generation)
            icon.name: "edit-undo"
            visible: page.hasMore
            enabled: !page.system.running

            onTriggered: page.review(true)
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]

    Component.onCompleted: page.rescue.load_impact()

    Component {
        id: comparePage

        ComparePage {
            app: page.app
        }
    }

    Component {
        id: reviewPage

        ReviewPage {
            id: review

            property bool everything: false

            title: review.everything ? qsTr("Undo Everything Since %1").arg(page.generation) : qsTr("Undo the Last Save")
            app: page.app
            plan: page.rescue.review
            busy: page.rescue.reviewing
            busyText: qsTr("Reading the save…")
            refused: !review.busy && review.plan.length === 0
            refusal: page.rescue.refusal.length > 0 ? page.rescue.refusal : qsTr("The saves take each other back, so no file would change.")
            commitNote: page.active ? qsTr("Generation %1 becomes the default at boot first, which asks for your password. Then git adds one new commit for each undone save. The old commits stay in the history.").arg(page.generation) : qsTr("Git adds one new commit for each undone save. The old commits stay in the history.")

            onConfirmed: {
                page.app.pageStack.removePage(review);
                page.rescue.undo();
            }
            onClosed: page.app.pageStack.removePage(review)
        }
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Controls.Label {
            objectName: "rescueText"
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: page.active ? qsTr("This machine started generation %1, the default is %2. The next restart starts %2 again, unless you keep %1.").arg(page.generation).arg(page.defaultGeneration) : qsTr("Generation %1 is no longer older than the default one.").arg(page.generation)
        }

        GridLayout {
            columns: 2
            columnSpacing: Kirigami.Units.largeSpacing

            Controls.Label {
                Layout.alignment: Qt.AlignTop
                text: qsTr("Started: generation %1").arg(page.generation)
                font.bold: true
            }

            Controls.Label {
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                text: page.describe(page.found?.started)
            }

            Controls.Label {
                Layout.alignment: Qt.AlignTop
                text: qsTr("Default: generation %1").arg(page.defaultGeneration)
                font.bold: true
            }

            Controls.Label {
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                text: page.describe(page.found?.default)
            }
        }

        Kirigami.InlineMessage {
            objectName: "rescueWorking"
            Layout.fillWidth: true
            visible: page.working
            text: qsTr("This runs in the Console. It can wait there for a password, a passphrase or a touch of your security key.")

            actions: Kirigami.Action {
                text: qsTr("Console")
                icon.name: "dialog-scripts"

                onTriggered: page.app.showSection("log")
            }
        }

        ErrorMessage {
            objectName: "rescueProblem"
            Layout.fillWidth: true
            problem: page.message.length > 0 ? page.message : page.rescue.problem

            actions: Kirigami.Action {
                text: qsTr("History")
                icon.name: "view-history"

                onTriggered: page.app.showSection("history")
            }
        }

        Kirigami.InlineMessage {
            objectName: "rescueUndone"
            Layout.fillWidth: true
            visible: page.rescue.undone && !page.system.running
            type: Kirigami.MessageType.Positive
            text: qsTr("The undo is committed. The system still has to be built from it.")

            actions: [
                Kirigami.Action {
                    objectName: "rescueTestBuild"
                    text: qsTr("Test Build")
                    icon.name: "run-build"
                    visible: page.system.capabilities.rebuild.includes("build")

                    onTriggered: page.rebuild("build")
                },
                Kirigami.Action {
                    objectName: "rescueRebuild"
                    text: qsTr("Rebuild and Switch")
                    icon.name: "run-build-install"
                    visible: page.system.capabilities.rebuild.includes("switch")

                    onTriggered: page.rebuild("switch")
                }
            ]
        }

        Kirigami.InlineMessage {
            objectName: "rescueNoRecord"
            Layout.fillWidth: true
            visible: !page.rescue.undone && page.saves.length === 0
            text: qsTr("There is no record of the save that generation %1 came from, so it cannot be undone here. DrakeFlake records each save that it commits itself. History can restore earlier generated settings. Your own files and flake.lock stay as they are then.").arg(page.defaultGeneration)

            actions: Kirigami.Action {
                text: qsTr("History")
                icon.name: "view-history"

                onTriggered: page.app.showSection("history")
            }
        }

        SectionHeading {
            visible: page.saves.length > 0
            text: qsTr("Saves Since Generation %1").arg(page.generation)
        }

        Repeater {
            model: page.saves

            delegate: RescueCommit {
                required property var modelData

                objectName: "rescueSave"
                Layout.fillWidth: true
                commit: modelData.commit
                body: modelData.body
                place: modelData.in_default ? qsTr("in generation %1").arg(page.defaultGeneration) : qsTr("in a generation before %1").arg(page.defaultGeneration)
            }
        }

        SectionHeading {
            visible: page.others.length > 0
            text: qsTr("Other Commits From That Time")
        }

        Repeater {
            model: page.others.slice(0, page.shownCommits)

            delegate: RescueCommit {
                required property var modelData

                objectName: "rescueOther"
                Layout.fillWidth: true
                commit: modelData
            }
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.others.length > page.shownCommits
            opacity: 0.75
            text: qsTr("… and %1 more").arg(page.others.length - page.shownCommits)
        }

        LabelButton {
            objectName: "rescueCompare"
            visible: (page.found?.from ?? "").length > 0
            text: qsTr("Compare the Settings…")
            icon.name: "vcs-diff"

            onClicked: Helpers.push(page.app.pageStack, page.app.createPage(comparePage, {
                pickedFrom: page.found.from,
                to: page.found.to
            }))
        }

        SectionHeading {
            text: qsTr("What Generation %1 Changed").arg(page.defaultGeneration)
        }

        LoadingMessage {
            Layout.fillWidth: true
            visible: page.rescue.comparing
            text: qsTr("Comparing both generations…")
        }

        ErrorMessage {
            Layout.fillWidth: true
            problem: page.rescue.impact_error
        }

        ImpactReport {
            objectName: "rescueImpact"
            Layout.fillWidth: true
            impact: page.rescue.impact
        }

        SectionHeading {
            visible: page.active
            text: qsTr("Before You Clean Up")
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.active
            wrapMode: Text.Wrap
            text: qsTr("Keep generation %1 before a cleanup. A cleanup with nh keeps the default generation and the newest ones, so it can delete the one that runs.").arg(page.generation)
        }

        LabelButton {
            visible: page.active
            text: qsTr("Cleanup")
            icon.name: "edit-clear-all"

            onClicked: page.app.showSection("cleanup")
        }
    }
}
