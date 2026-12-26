pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../main/explanations.js" as Explanations
import "../main/helpers.js" as Helpers
import "../pages/packages"

// What an error of Nix means. The buttons open something or start what the user could start elsewhere.
ColumnLayout {
    id: card

    required property var app
    // An explanation of the hub, or `null` for no card.
    required property var explained
    // Only the last run can be evaluated again.
    property var trace: null
    readonly property string key: card.explained?.key ?? ""
    readonly property var places: (card.explained?.places ?? []).concat(card.trace?.places ?? []).filter(place => place.local)
    readonly property var packages: card.explained?.packages ?? []
    readonly property bool hasSetting: card.key.length > 0 && card.explained.name.includes(".") && ["unknown-option", "wrong-type", "conflict", "no-value", "assertion"].includes(card.key) && [card.app.optionModel, card.app.homeModel].some(model => card.knows(model))
    readonly property string retry: card.key === "network" ? card.explained.retry : ""
    readonly property bool running: card.app.systemModel.running
    readonly property string quoted: card.explained ? Explanations.quoted(card.explained) : ""

    function knows(model: var): bool {
        void model?.revision;
        return model !== null && "name" in model.details(card.explained.name);
    }

    function traceText(): string {
        if (card.trace === null || card.key !== "recursion")
            return "";
        if (card.trace.running)
            return qsTr("Evaluating again…");
        if (card.trace.error.length > 0)
            return card.trace.error;
        if (card.trace.state === "evaluates")
            return qsTr("The configuration evaluates now.");
        if (card.trace.state === "places")
            return card.trace.places.length > 0 ? qsTr("The error goes through: %1").arg(Explanations.listed(card.trace.places)) : qsTr("No file of the flake is part of the error.");
        return "";
    }

    function tryAgain(): void {
        if (card.retry === "load")
            card.app.systemModel.reload();
        else
            card.app.systemModel.rebuild(card.retry);
    }

    objectName: "errorExplanation"
    visible: card.explained !== null
    spacing: 0

    Kirigami.InlineMessage {
        objectName: "explanationText"
        Layout.fillWidth: true
        visible: card.explained !== null
        type: Kirigami.MessageType.Error
        text: card.explained ? Helpers.richLines(Explanations.describe(card.explained).concat(card.traceText()).filter(line => line.length > 0)) : ""

        actions: [
            Kirigami.Action {
                objectName: "explainOpen"
                text: qsTr("Open in Editor")
                icon.name: "document-edit"
                visible: card.places.length > 0
                tooltip: card.places.length > 0 ? Helpers.richText(Explanations.place(card.places[0])) : ""

                onTriggered: card.app.optionModel.open_in_editor(card.places[0].file, card.places[0].line)
            },
            Kirigami.Action {
                objectName: "explainSetting"
                text: qsTr("Show Setting")
                icon.name: "configure"
                visible: card.hasSetting

                onTriggered: Helpers.showOptionOf(card.app, card.explained.name)
            },
            Kirigami.Action {
                objectName: "explainUpgrade"
                text: qsTr("Open Upgrade Assistant")
                icon.name: "system-upgrade"
                visible: card.key === "unknown-option" || (card.key === "assertion" && !card.hasSetting)

                onTriggered: card.app.showSection("upgrade")
            },
            Kirigami.Action {
                objectName: "explainSearch"
                text: qsTr("Search Packages")
                icon.name: "search"
                visible: card.explained?.inPackages ?? false

                onTriggered: {
                    card.app.packageQuery = card.explained.name;
                    card.app.packageView = "packages";
                    card.app.showSection("packages");
                }
            },
            Kirigami.Action {
                objectName: "explainAllow"
                text: qsTr("Allow…")
                icon.name: "lock"
                visible: (card.explained?.problem ?? null) !== null

                onTriggered: policyDialog.show(card.explained.problem)
            },
            Kirigami.Action {
                objectName: "explainCopyHash"
                text: qsTr("Copy New Hash")
                icon.name: "edit-copy"
                visible: card.key === "hash-mismatch"

                onTriggered: clipboard.copyText(card.explained.got)
            },
            Kirigami.Action {
                objectName: "explainBuildLog"
                text: qsTr("Show Build Log")
                icon.name: "text-x-log"
                visible: card.key === "builder-failed"
                enabled: !card.running

                onTriggered: card.app.installedModel.show_build_log(card.explained.derivation)
            },
            Kirigami.Action {
                objectName: "explainPackage"
                text: card.packages.length > 1 ? qsTr("Show %1").arg(card.packages[0]) : qsTr("Show Package")
                icon.name: "package"
                visible: card.packages.length > 0 && card.key !== "refused"

                onTriggered: card.app.showPackage(card.packages[0])
            },
            Kirigami.Action {
                objectName: "explainOtherPackage"
                text: qsTr("Show %1").arg(card.packages[1] ?? "")
                icon.name: "package"
                visible: card.packages.length > 1

                onTriggered: card.app.showPackage(card.packages[1])
            },
            Kirigami.Action {
                objectName: "explainCleanup"
                text: qsTr("Open Cleanup")
                icon.name: "edit-clear-all"
                visible: card.key === "disk-full"

                onTriggered: card.app.showSection("cleanup")
            },
            Kirigami.Action {
                objectName: "explainRetry"
                text: qsTr("Try Again")
                icon.name: "view-refresh"
                visible: card.retry.length > 0
                enabled: !card.running

                onTriggered: card.tryAgain()
            },
            Kirigami.Action {
                objectName: "explainUnitLog"
                text: qsTr("Show Log of the Unit")
                icon.name: "text-x-log"
                visible: card.key === "unit-failed"
                enabled: !card.running

                onTriggered: card.app.consoleModel.show_unit_log(card.explained.names[0], card.explained.ofUser)
            },
            Kirigami.Action {
                objectName: "explainGoBack"
                text: qsTr("Go Back…")
                icon.name: "document-revert"
                visible: card.key === "unit-failed"

                onTriggered: card.app.showSection("generations")
            },
            Kirigami.Action {
                objectName: "explainTrack"
                text: qsTr("Track in Git")
                icon.name: "vcs-normal"
                visible: card.explained?.managed ?? false
                enabled: !card.running

                onTriggered: card.app.systemModel.track_in_git()
            },
            Kirigami.Action {
                objectName: "explainTrace"
                text: qsTr("Find the Files")
                icon.name: "search"
                visible: card.key === "recursion" && card.trace !== null
                enabled: !card.running && !(card.trace?.running ?? false)
                tooltip: qsTr("Evaluates the configuration again and names the files of the flake that the error goes through")

                onTriggered: card.app.consoleModel.trace_error()
            },
            Kirigami.Action {
                objectName: "explainCopy"
                text: qsTr("Copy")
                icon.name: "edit-copy"
                visible: card.key === "unknown"

                onTriggered: clipboard.copyText(card.quoted)
            }
        ]
    }

    Repeater {
        model: card.places.length > 1 ? card.places : []

        delegate: Kirigami.LinkButton {
            required property var modelData

            objectName: "explainPlace"
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignLeft
            elide: Text.ElideMiddle
            textFormat: Text.PlainText
            text: Explanations.place(modelData)

            onClicked: card.app.optionModel.open_in_editor(modelData.file, modelData.line)
        }
    }

    Repeater {
        model: card.key === "unit-failed" ? card.explained.names.slice(1) : []

        delegate: Kirigami.LinkButton {
            required property string modelData

            objectName: "explainOtherUnit"
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignLeft
            elide: Text.ElideMiddle
            textFormat: Text.PlainText
            enabled: !card.running
            text: qsTr("Show the log of %1").arg(modelData)

            onClicked: card.app.consoleModel.show_unit_log(modelData, card.explained.ofUser)
        }
    }

    CodeBlock {
        objectName: "explanationQuote"
        Layout.fillWidth: true
        visible: card.quoted.length > 0
        highlightNix: false
        text: card.quoted
    }

    PolicyDialog {
        id: policyDialog

        changes: card.app.changeModel
    }

    Clipboard {
        id: clipboard
    }
}
