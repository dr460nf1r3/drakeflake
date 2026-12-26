pragma ComponentBehavior: Bound

import QtQuick

import "../../components"
import "../../main/helpers.js" as Helpers

// What the page of a dependency tree and the tab of a package have in common.
QtObject {
    id: tree

    required property var app
    // Shows the rows.
    required property ListView view
    readonly property var dependencies: tree.app.dependenciesModel
    readonly property var installed: tree.app.installedModel
    readonly property bool down: tree.dependencies?.way !== "users"
    property string query: ""
    property string error: ""
    readonly property var found: {
        void tree.dependencies?.revision;
        return tree.query.length > 0 ? tree.dependencies.search(tree.query) : null;
    }
    readonly property string matchText: {
        const listed = tree.found?.rows.length ?? 0;
        return listed < (tree.found?.matches ?? 0) ? qsTr("%1 matches, the first %2 are listed").arg(Helpers.count(tree.found.matches)).arg(listed) : Helpers.matches(listed);
    }
    readonly property Clipboard clipboard: Clipboard {
    }

    signal cleared

    function reset(): void {
        tree.query = "";
        tree.error = "";
        tree.view.currentIndex = -1;
        tree.cleared();
    }

    function goTo(row: int): void {
        tree.view.currentIndex = row;
        tree.view.positionViewAtIndex(row, ListView.Contain);
    }

    function leadTo(path: string): void {
        const row = tree.dependencies.lead_to(path);
        tree.reset();
        tree.goTo(row);
    }

    function showLog(path: string): void {
        tree.error = tree.installed.show_build_log(path);

        if (tree.error.length === 0)
            tree.app.showSection("log");
    }

    function copy(path: string): void {
        tree.clipboard.copyText(path);
    }
}
