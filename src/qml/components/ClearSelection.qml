pragma ComponentBehavior: Bound

import QtQuick

// Other rows in the list must not inherit the highlight of the row picked before.
QtObject {
    id: selection

    required property ItemView view
    // What holds the rows. A DelegateModel has no signals about them.
    property var rows: selection.view.model
    // Names an entry. A search replaces rows in place, which only shows in this role.
    property string role: ""
    readonly property var entry: selection.role.length > 0 && selection.view.currentItem ? selection.view.currentItem[selection.role] : undefined
    property Item picked: null
    readonly property Connections resets: Connections {
        function onModelReset(): void {
            selection.clear();
        }

        // Qt marks the next row that arrives, unless the index was cleared before its row went away.
        function onRowsAboutToBeRemoved(parent: var, first: int, last: int): void {
            if (first <= selection.view.currentIndex && selection.view.currentIndex <= last)
                selection.clear();
        }

        // An array model has no signals, and a new array is a new model.
        target: typeof selection.rows?.modelReset === "function" ? selection.rows : null
        ignoreUnknownSignals: true
    }
    readonly property Connections swaps: Connections {
        function onModelChanged(): void {
            selection.clear();
        }

        target: selection.view
    }

    // Qt marks the first row of a new model, and a row that is no longer current keeps the focus it got.
    function clear(): void {
        if (selection.view.currentItem !== null)
            selection.view.currentItem.focus = false;
        selection.view.currentIndex = -1;
    }

    onEntryChanged: {
        if (selection.picked !== null && selection.picked === selection.view.currentItem)
            Qt.callLater(selection.clear);
        selection.picked = selection.view.currentItem;
    }
}
