pragma ComponentBehavior: Bound

import QtQuick

SearchField {
    id: field

    property string menuObjectName: ""

    // A page that writes the field from outside must not overwrite text still waiting for its search.
    readonly property bool pending: debounce.running

    signal queryEdited(string query)
    signal queryCommitted(string query)

    function clearSearch(): void {
        field.text = "";
        field.accepted();
    }

    // textEdited (not textChanged): restoring a saved query when the page is created must not search again.
    onTextEdited: {
        field.queryEdited(field.text);
        debounce.restart();
    }
    // The clear button empties the text without textEdited and then emits accepted.
    onAccepted: {
        debounce.stop();
        field.queryEdited(field.text);
        field.queryCommitted(field.text);
    }

    FieldMenu {
        objectName: field.menuObjectName
        target: field
    }

    Timer {
        id: debounce

        interval: 200

        onTriggered: field.queryCommitted(field.text)
    }
}
