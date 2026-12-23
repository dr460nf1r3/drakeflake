pragma ComponentBehavior: Bound

import QtQuick

// A reset or a new model shows other rows, so the row picked before must not stay highlighted.
QtObject {
    id: selection

    required property ListView view
    readonly property Connections resets: Connections {
        function onModelReset(): void {
            selection.clear();
        }

        // An array model has no signals, and a new array is a new model.
        target: selection.view.model && typeof selection.view.model.modelReset === "function" ? selection.view.model : null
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
}
