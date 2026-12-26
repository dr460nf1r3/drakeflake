pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

GridLayout {
    id: grid

    required property real labelColumnWidth
    property bool wide: true

    function arrange(): void {
        grid.wide = grid.width >= Kirigami.Units.gridUnit * 38;
    }

    Layout.fillWidth: true
    columns: grid.wide ? 2 : 1
    columnSpacing: Kirigami.Units.largeSpacing
    rowSpacing: Kirigami.Units.smallSpacing

    // A layout that changes its columns while it is arranged puts its rows on top of each other.
    onWidthChanged: Qt.callLater(grid.arrange)
}
