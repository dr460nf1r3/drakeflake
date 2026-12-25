pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

// The clear button of Kirigami logs a TypeError under Breeze whenever a field goes away.
// drakeflake-lint: allow(no-bare-component) This is the wrapper.
Kirigami.SearchField {
    id: field

    rightActions: []
    rightPadding: clearButton.width + Kirigami.Units.smallSpacing * 2
    focusSequences: []
    // It would pick a result while typing.
    autoAccept: false

    IconButton {
        id: clearButton

        objectName: "clearSearch"
        visible: field.text.length > 0
        text: qsTr("Clear search")
        icon.name: "edit-clear-locationbar-rtl"

        onClicked: {
            field.clear();
            field.accepted();
        }

        anchors {
            right: parent.right
            rightMargin: Kirigami.Units.smallSpacing
            verticalCenter: parent.verticalCenter
        }
    }
}
