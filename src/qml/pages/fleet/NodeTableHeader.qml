pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "columns.js" as Columns

Rectangle {
    id: header

    property var widths: ({})
    // The columns that fit, from NodeTable. A hidden column has no sort button.
    property var shown: []
    property real cellSpacing: Kirigami.Units.largeSpacing
    property string sortColumn: "node"
    property bool sortDescending: false

    signal sortRequested(string column)

    implicitHeight: line.implicitHeight
    color: Kirigami.Theme.backgroundColor

    Row {
        id: line

        leftPadding: Kirigami.Units.largeSpacing
        topPadding: Kirigami.Units.smallSpacing
        bottomPadding: Kirigami.Units.smallSpacing
        spacing: header.cellSpacing

        Item {
            width: header.widths.select || 0
            height: 1
        }

        Repeater {
            model: Columns.columns()

            delegate: Controls.AbstractButton {
                id: button

                required property var modelData
                readonly property bool active: header.sortColumn === button.modelData.id

                objectName: "fleetSort_" + button.modelData.id
                visible: header.shown.includes(button.modelData.id)
                padding: 0
                width: header.widths[button.modelData.id] || 0
                text: button.modelData.title
                Accessible.name: button.active ? (header.sortDescending ? qsTr("%1, sorted descending").arg(button.text) : qsTr("%1, sorted ascending").arg(button.text)) : qsTr("Sort by %1").arg(button.text)

                background: FocusFrame {
                    visible: button.visualFocus
                }
                contentItem: RowLayout {
                    spacing: Kirigami.Units.smallSpacing

                    Controls.Label {
                        objectName: "fleetSortTitle"
                        text: button.text
                        font.bold: true
                    }

                    Kirigami.Icon {
                        implicitWidth: Kirigami.Units.iconSizes.small
                        implicitHeight: Kirigami.Units.iconSizes.small
                        visible: button.active
                        source: header.sortDescending ? "view-sort-descending" : "view-sort-ascending"
                        Accessible.ignored: true
                    }

                    Item {
                        Layout.fillWidth: true
                    }
                }

                onClicked: header.sortRequested(button.modelData.id)
            }
        }
    }

    Kirigami.Separator {
        anchors {
            left: parent.left
            right: parent.right
            bottom: parent.bottom
        }
    }
}
