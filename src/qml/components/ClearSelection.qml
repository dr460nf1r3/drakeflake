pragma ComponentBehavior: Bound

import QtQuick

// A reset or a new model shows other rows, so the row picked before must not stay highlighted.
QtObject {
    id: selection

    required property ListView view
    readonly property Connections resets: Connections {
        function onModelReset(): void {
            selection.view.currentIndex = -1;
        }

        // An array model has no signals, and a new array is a new model.
        target: selection.view.model && typeof selection.view.model.modelReset === "function" ? selection.view.model : null
        ignoreUnknownSignals: true
    }
    readonly property Connections swaps: Connections {
        function onModelChanged(): void {
            selection.view.currentIndex = -1;
        }

        target: selection.view
    }
}
