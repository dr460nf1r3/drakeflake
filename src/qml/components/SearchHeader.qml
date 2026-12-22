pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Controls.Control {
    id: header

    required property bool clear
    default property alias rows: column.data

    padding: Kirigami.Units.largeSpacing

    background: SearchHeaderBackground {
        clear: header.clear
    }
    contentItem: ColumnLayout {
        id: column

        spacing: Kirigami.Units.smallSpacing
    }
}
