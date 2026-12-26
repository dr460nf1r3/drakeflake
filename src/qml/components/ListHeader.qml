import QtQuick
import QtQuick.Layouts

// A header whose height can change. The view would keep its place, and the part of the header in sight would move away.
ColumnLayout {
    id: header

    readonly property ListView view: ListView.view
    property real placedHeight: 0
    // How far the view is scrolled from the top of the header.
    property real scrolled: 0

    // The view may now end above its present place.
    function settle(): void {
        header.view?.returnToBounds();
    }

    width: header.view ? header.view.width : 0
    spacing: 0

    onHeightChanged: {
        const inSight = header.view !== null && header.scrolled < Math.max(1, header.placedHeight);
        header.placedHeight = header.height;

        if (inSight) {
            header.view.contentY = Math.min(0, header.scrolled - header.height);
            Qt.callLater(header.settle);
        }
    }

    Connections {
        function onContentYChanged(): void {
            // Qt moves the view itself when the header gets smaller.
            if (header.height === header.placedHeight)
                header.scrolled = header.view.contentY + header.height;
        }

        target: header.view
    }
}
