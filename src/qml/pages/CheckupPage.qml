pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "checkup"
import "review"

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var checkup: page.app.checkupModel
    readonly property bool canFix: !page.app.systemModel.running && !page.checkup.checking
    property string kind: ""
    readonly property var rows: page.kind.length > 0 ? page.checkup.rows.filter(row => row.kind === page.kind) : page.checkup.rows
    readonly property bool searching: page.checkup.useless.searching
    readonly property var fixable: page.rows.filter(row => row.fixable).map(row => row.id)

    function countOf(kind: string): int {
        return page.checkup.rows.filter(row => row.kind === kind).length;
    }

    function reviewFixes(ids: var): void {
        const proves = page.checkup.rows.some(row => row.kind === "useless" && ids.includes(row.id));
        page.checkup.plan_fixes(ids);
        Helpers.push(page.app.pageStack, page.app.createPage(fixes, {
            proves: proves
        }));
    }

    title: qsTr("Check-Up")

    actions: [
        Kirigami.Action {
            objectName: "checkupFixAll"
            text: qsTr("Fix All…")
            icon.name: "tools-wizard"
            tooltip: qsTr("Show the changes for everything in the list that can be fixed")
            enabled: page.canFix && page.fixable.length > 0

            onTriggered: page.reviewFixes(page.fixable)
        },
        Kirigami.Action {
            id: uselessAction

            objectName: "checkupUseless"
            text: page.searching ? qsTr("Stop Searching") : qsTr("Find Settings Without Effect")
            icon.name: page.searching ? "process-stop" : "search"
            tooltip: qsTr("Evaluate every setting in your files. This takes longer than the check.")
            enabled: page.searching || page.checkup.checked && !page.checkup.checking

            onTriggered: {
                if (!page.searching)
                    page.kind = "useless";

                page.checkup.search_useless();
            }
        },
        Kirigami.Action {
            id: checkAction

            objectName: "checkupCheck"
            displayHint: Kirigami.DisplayHint.KeepVisible
            text: page.checkup.checking ? qsTr("Cancel") : qsTr("Check for Leftovers")
            icon.name: page.checkup.checking ? "process-stop" : "view-refresh"
            tooltip: page.checkup.checking ? qsTr("Stop the check") : qsTr("Read the files and the inputs of your flake again")

            onTriggered: {
                if (page.checkup.checking)
                    page.checkup.cancel();
                else
                    page.checkup.check();
            }
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Controls.Label {
                text: qsTr("Show")
            }

            FilterPicker {
                objectName: "checkupKind"
                Layout.fillWidth: true
                Layout.maximumWidth: Kirigami.Units.gridUnit * 16
                options: [
                    {
                        label: qsTr("Everything (%1)").arg(page.checkup.rows.length),
                        value: ""
                    },
                    {
                        label: qsTr("Unused Inputs (%1)").arg(page.countOf("unused")),
                        value: "unused"
                    },
                    {
                        label: qsTr("Second Copies (%1)").arg(page.countOf("copy")),
                        value: "copy"
                    },
                    {
                        label: qsTr("Repeated Packages (%1)").arg(page.countOf("package")),
                        value: "package"
                    },
                    {
                        label: qsTr("Dead Code (%1)").arg(page.countOf("dead")),
                        value: "dead"
                    },
                    {
                        label: qsTr("Improvements (%1)").arg(page.countOf("lint")),
                        value: "lint"
                    },
                    {
                        label: qsTr("Settings Without Effect (%1)").arg(page.countOf("useless")),
                        value: "useless"
                    }
                ]
                currentValue: page.kind
                purpose: qsTr("Show")

                onPicked: value => page.kind = value
            }
        }

        Kirigami.InlineMessage {
            objectName: "checkupMissing"
            Layout.fillWidth: true
            visible: page.checkup.missing.length > 0
            type: Kirigami.MessageType.Information
            text: {
                if (page.checkup.missing.length > 1)
                    return qsTr("deadnix finds dead code and statix finds what can be written better. Neither is installed.");

                return page.checkup.missing.includes("deadnix") ? qsTr("deadnix finds dead code. It is not installed.") : qsTr("statix finds what can be written better. It is not installed.");
            }

            actions: [
                Kirigami.Action {
                    objectName: "showDeadnix"
                    text: qsTr("Show deadnix")
                    icon.name: "package"
                    visible: page.checkup.missing.includes("deadnix")

                    onTriggered: page.app.showPackage("deadnix")
                },
                Kirigami.Action {
                    objectName: "showStatix"
                    text: qsTr("Show statix")
                    icon.name: "package"
                    visible: page.checkup.missing.includes("statix")

                    onTriggered: page.app.showPackage("statix")
                }
            ]
        }

        Kirigami.InlineMessage {
            objectName: "checkupProblems"
            Layout.fillWidth: true
            visible: page.checkup.problems.length > 0
            type: Kirigami.MessageType.Warning
            text: Helpers.richLines(page.checkup.problems)
        }

        Kirigami.InlineMessage {
            objectName: "checkupError"
            Layout.fillWidth: true
            visible: page.checkup.checked && page.checkup.error.length > 0
            type: Kirigami.MessageType.Error
            text: Helpers.richText(page.checkup.error)

            // The built-in close button writes `visible` and ends its binding.
            actions: [
                Kirigami.Action {
                    text: qsTr("Dismiss")
                    icon.name: "dialog-close"
                    displayHint: Kirigami.DisplayHint.IconOnly

                    onTriggered: page.checkup.dismiss_error()
                }
            ]
        }
    }

    PageLoad {
        owner: page
        targetReady: page.app.systemModel.target_ready

        onLoad: page.checkup.load()
    }

    Component {
        id: fixes

        ReviewPage {
            id: review

            property bool proves: false

            app: page.app
            title: qsTr("Review Fixes")
            plan: page.checkup.plan
            busy: page.checkup.planning
            busyExplanation: review.proves ? qsTr("Every host that uses the files is evaluated with and without the settings.") : ""
            refused: page.checkup.plan.length === 0
            refusal: page.checkup.error
            notes: page.checkup.useless.notes

            onConfirmed: {
                page.checkup.apply_plan();
                page.app.pageStack.removePage(review);
            }
            onClosed: {
                page.checkup.drop_plan();
                page.app.pageStack.removePage(review);
            }
        }
    }

    ListView {
        id: list

        objectName: "checkupList"
        model: page.rows
        currentIndex: -1

        delegate: FindingRow {
            id: row

            canFix: page.canFix

            onPlaceRequested: page.app.optionModel.open_in_editor(row.modelData.path, row.modelData.line)
            onFixRequested: page.reviewFixes([row.modelData.id])
        }

        ClearSelection {
            view: list
        }

        LoadingMessage {
            readonly property bool searchesHere: page.kind === "useless" && page.checkup.checked

            objectName: "checkupPlaceholder"
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count === 0
            busy: page.checkup.checking || searchesHere && page.searching
            helpfulAction: {
                if (busy)
                    return null;

                if (searchesHere && !page.checkup.useless.searched)
                    return uselessAction;

                return page.checkup.checked ? null : checkAction;
            }
            icon.name: {
                if (busy)
                    return "";

                if (searchesHere && !page.checkup.useless.searched)
                    return "search";

                if (page.checkup.checked)
                    return "dialog-ok-apply";

                return page.checkup.error.length > 0 ? "data-error" : "view-calendar-tasks";
            }
            text: {
                if (page.checkup.checking)
                    return qsTr("Checking the flake…");

                if (searchesHere && page.searching)
                    return qsTr("Looking for settings without effect…");

                if (searchesHere && !page.checkup.useless.searched)
                    return qsTr("Not searched yet");

                if (page.checkup.checked)
                    return page.checkup.rows.length > 0 ? qsTr("Nothing of this kind") : qsTr("Nothing to tidy up");

                return page.checkup.error.length > 0 ? qsTr("The check failed") : qsTr("Not checked yet");
            }
            explanation: {
                if (searchesHere && !busy && !page.checkup.useless.searched)
                    return qsTr("Finds settings in your files that can go without a change to the system.");

                if (page.checkup.checking || page.checkup.checked)
                    return "";

                if (page.checkup.error.length > 0)
                    return Helpers.richText(page.checkup.error);

                return qsTr("Finds inputs nothing uses, inputs with their own copy of another one, dead code and what can be written better.");
            }
        }
    }
}
