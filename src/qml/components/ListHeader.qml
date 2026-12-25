import QtQuick
import QtQuick.Layouts

// A header whose height can change. The view would keep its place, and the top of the header would move out of sight.
ColumnLayout {
    id: header

    readonly property ListView view: ListView.view
    property real placedHeight: 0

    width: header.view ? header.view.width : 0
    spacing: 0

    onHeightChanged: {
        const wasAtTop = header.view !== null && header.view.contentY <= 1 - header.placedHeight;
        header.placedHeight = header.height;
        if (wasAtTop)
            header.view.positionViewAtBeginning();
    }
}
