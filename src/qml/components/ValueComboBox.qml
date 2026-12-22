pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls

Controls.ComboBox {
    id: box

    property var value

    signal chosen(var value)

    function syncIndex(): void {
        box.currentIndex = Math.max(0, box.indexOfValue(box.value));
    }

    textRole: "text"
    valueRole: "value"

    Component.onCompleted: box.syncIndex()
    onValueChanged: {
        if (box.currentValue !== box.value)
            box.syncIndex();
    }
    onModelChanged: Qt.callLater(box.syncIndex)
    onActivated: box.chosen(box.currentValue)
}
