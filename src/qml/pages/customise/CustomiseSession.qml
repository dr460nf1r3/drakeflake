pragma ComponentBehavior: Bound

import QtQml.Models
import QtQuick

// What the Customise tab of a package holds, also while another tab is shown.
QtObject {
    id: session

    required property var app
    required property string attr
    // The channel or pull request the package comes from.
    required property string source
    required property string place
    required property bool shown
    // The package that the model holds for this page.
    property string opened: ""
    // The program below a wrapper only matters when the wrapper uses it.
    property string everywhereFor: ""
    property string picked: "arguments"
    // What was typed for a build field and not taken. Staged without it, the change would not be what the page shows.
    property var refused: ({})
    property bool testing: false
    readonly property string refusal: {
        if (session.source.length > 0)
            return qsTr("This package comes from %1. Only the package of your nixpkgs can be customised.").arg(session.source);

        return session.place.length > 0 ? qsTr("A customised package applies to the whole system. Choose that under “Applies to” first.") : "";
    }
    readonly property bool wanted: session.shown && session.attr.length > 0 && session.refusal.length === 0
    readonly property bool isOpen: session.opened.length > 0
    readonly property var customise: session.app.customiseModel
    readonly property var info: (session.isOpen ? session.customise?.info : null) ?? null
    readonly property var draft: session.customise?.draft ?? ({})
    readonly property string view: session.picked === "arguments" && session.info?.arguments === 0 ? "build" : session.picked
    readonly property bool complete: session.info !== null && Object.keys(session.refused).length === 0
    readonly property bool idle: !session.isOpen || session.customise?.job === ""
    readonly property bool changed: session.isOpen && session.customise?.changed === true
    readonly property bool canCheck: session.complete && session.idle && session.draft.empty === false
    readonly property DelegateModel rows: DelegateModel {
        model: session.isOpen ? session.customise : null

        delegate: ArgumentRow {
            id: row

            onSwitched: on => session.customise.set_argument(row.name, "switch", on)
            onReset: session.customise.reset_argument(row.name)
            onEditRequested: session.editRequested(row.name)
        }
    }
    readonly property Connections changes: Connections {
        function onUnstagedChanged(): void {
            session.keepDraft();
        }

        target: session.customise
    }

    signal editRequested(string name)
    signal unwrappedRequested(string attr)

    function follow(): void {
        if (session.opened === session.attr)
            return;

        if (session.wanted)
            session.load();
        else
            session.close();
    }

    function load(): void {
        session.refused = {};
        session.testing = false;
        session.opened = session.attr;
        session.customise.open(session.attr, session.everywhereFor === session.attr, session.app.drafts.customised(session.attr));
        session.keepDraft();
    }

    function close(): void {
        const attr = session.opened;
        session.opened = "";
        session.picked = "arguments";

        // Another page may have opened its package by now.
        if (attr.length > 0 && session.customise.attr === attr)
            session.customise.close();
    }

    function keepDraft(): void {
        if (session.isOpen && session.customise.attr === session.opened)
            session.app.drafts.keepCustomised(session.opened, session.customise.unstaged);
    }

    function keepTyped(name: string, text: string, problem: string): void {
        const refused = Object.assign({}, session.refused);
        delete refused[name];

        session.refused = problem.length === 0 ? refused : Object.assign(refused, {
            [name]: {
                text: text,
                problem: problem
            }
        });
    }

    function openUnwrapped(): void {
        session.everywhereFor = session.info.unwrapped;
        session.unwrappedRequested(session.info.unwrapped);
    }

    function checkOrCancel(): void {
        if (session.idle)
            session.customise.check();
        else
            session.customise.cancel();
    }

    function testBuild(): void {
        session.customise.test_build();
        session.testing = session.customise.error.length === 0;
    }

    function remove(): void {
        session.refused = {};
        session.customise.remove();
    }

    // Deferred: the page sets the package and the tab one after the other.
    onAttrChanged: Qt.callLater(session.follow)
    onWantedChanged: Qt.callLater(session.follow)
    Component.onCompleted: Qt.callLater(session.follow)
    Component.onDestruction: session.close()
}
