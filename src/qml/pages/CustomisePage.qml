pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "customise"
import "pins"

Kirigami.ScrollablePage {
    id: page

    required property var app
    property string attr: ""
    // The program below a wrapper only matters when the wrapper uses it.
    property bool everywhere: false
    property string picked: "arguments"
    readonly property var customise: page.app.customiseModel
    readonly property var info: page.customise.info
    readonly property var draft: page.customise.draft
    readonly property string view: page.picked === "arguments" && page.info?.arguments === 0 ? "build" : page.picked
    readonly property alias argumentSheet: sheet
    readonly property alias pinSheet: pins
    // What was typed for a build field and not taken. Staged without it, the change would not be what the page shows.
    property var refused: ({})
    readonly property bool complete: page.info !== null && Object.keys(page.refused).length === 0
    readonly property bool idle: page.customise.job.length === 0

    function load(): void {
        if (page.attr.length > 0)
            page.customise.open(page.attr, page.everywhere, page.app.drafts.customised(page.attr));

        page.keepDraft();
    }

    // The model still holds the package before this one while the page loads.
    function keepDraft(): void {
        if (page.attr.length > 0 && page.customise.attr === page.attr)
            page.app.drafts.keepCustomised(page.attr, page.customise.unstaged);
    }

    function keepTyped(name: string, text: string, problem: string): void {
        const refused = Object.assign({}, page.refused);
        delete refused[name];

        page.refused = problem.length === 0 ? refused : Object.assign(refused, {
            [name]: {
                text: text,
                problem: problem
            }
        });
    }

    function openUnwrapped(): void {
        page.everywhere = true;
        page.attr = page.info.unwrapped;
    }

    title: qsTr("Customise %1").arg(page.attr)

    actions: [
        Kirigami.Action {
            objectName: "customiseStage"
            text: qsTr("Stage")
            icon.name: "list-add"
            enabled: page.complete && page.idle && page.customise.changed
            tooltip: qsTr("Check the package and add it to the changes")

            onTriggered: page.customise.stage()
        },
        Kirigami.Action {
            objectName: "customiseCheck"
            text: page.idle ? qsTr("Check") : qsTr("Cancel")
            icon.name: page.idle ? "dialog-ok" : "process-stop"
            enabled: page.info !== null && (!page.idle || (page.complete && !page.draft.empty))
            tooltip: qsTr("Let Nix evaluate the package without building it")

            onTriggered: {
                if (page.idle)
                    page.customise.check();
                else
                    page.customise.cancel();
            }
        },
        Kirigami.Action {
            objectName: "customiseTest"
            text: qsTr("Test Build")
            icon.name: "run-build"
            enabled: page.complete && page.idle && !page.draft.empty && !page.app.systemModel.running
            visible: page.app.systemModel.capabilities.native
            tooltip: qsTr("Build only this package on this machine")

            onTriggered: {
                page.customise.test_build();
                header.testing = page.customise.error.length === 0;
            }
        },
        Kirigami.Action {
            text: qsTr("Remove Customisation")
            icon.name: "edit-delete"
            visible: page.draft.customised
            enabled: page.idle
            displayHint: Kirigami.DisplayHint.AlwaysHide

            onTriggered: {
                page.refused = {};
                page.customise.remove();
            }
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]
    header: CustomiseHeader {
        id: header

        app: page.app
        attr: page.attr
        view: page.view

        onViewPicked: view => page.picked = view
        onUnwrappedRequested: page.openUnwrapped()
        onPullRequested: number => {
            pins.showPull({
                number: number,
                state: ""
            });
            pins.setAttr(page.attr);
        }
    }

    // Deferred: `attr` is assigned while the page is still being created.
    onAttrChanged: {
        page.refused = {};
        Qt.callLater(page.load);
    }
    Component.onDestruction: {
        // Another page may have opened its package by now.
        if (page.customise.attr === page.attr)
            page.customise.close();
    }

    Component {
        id: buildSection

        Controls.Control {
            width: ListView.view ? ListView.view.width : 0
            padding: Kirigami.Units.largeSpacing

            contentItem: BuildChanges {
                app: page.app
                refused: page.refused

                onExtraTyped: (name, text, problem) => page.keepTyped(name, text, problem)
                onUnwrappedRequested: page.openUnwrapped()
            }
        }
    }

    Component {
        id: sourceSection

        Controls.Control {
            width: ListView.view ? ListView.view.width : 0
            padding: Kirigami.Units.largeSpacing

            contentItem: SourceChanges {
                customise: page.customise

                onChannelRequested: pins.showPackage(page.attr)
            }
        }
    }

    Connections {
        function onUnstagedChanged(): void {
            page.keepDraft();
        }

        target: page.customise
    }

    ArgumentSheet {
        id: sheet

        customise: page.customise
        packages: page.app.packageModel
    }

    PinSheet {
        id: pins

        pins: page.app.pinsModel
        darwin: page.app.systemModel.kind === "darwin" || (page.app.systemModel.kind === "home" && page.app.macos)

        onStaged: page.app.showSection("changes")
    }

    ListView {
        id: list

        objectName: "argumentList"
        model: page.view === "arguments" ? page.customise : null
        currentIndex: -1
        header: {
            if (!page.info || page.view === "arguments")
                return null;

            return page.view === "build" ? buildSection : sourceSection;
        }

        delegate: ArgumentRow {
            id: row

            onSwitched: on => page.customise.set_argument(row.name, "switch", on)
            onReset: page.customise.reset_argument(row.name)
            onEditRequested: sheet.show(row.name)
        }

        // The view stays at the end of the last row when the taller header arrives.
        onHeaderItemChanged: Qt.callLater(() => list.contentY = list.originY)

        LoadingMessage {
            objectName: "customisePlaceholder"
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: page.info === null || (page.view === "arguments" && list.count === 0)
            busy: page.customise.job === "load"
            icon.name: {
                if (page.customise.job === "load")
                    return "";

                return page.info === null ? "data-error" : "search";
            }
            text: {
                if (page.customise.job === "load")
                    return qsTr("Reading the arguments…");

                return page.info === null ? qsTr("The package cannot be read") : qsTr("No matching argument");
            }
            explanation: page.info === null ? Helpers.richText(page.customise.error) : ""
        }
    }
}
