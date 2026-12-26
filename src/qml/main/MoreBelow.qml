pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

// Fades out the end of a list that goes on, since the scroll bar hides itself.
Rectangle {
    id: more

    required property Flickable list

    objectName: "moreBelow"
    visible: more.list.contentY + more.list.height < more.list.contentHeight - Kirigami.Units.smallSpacing
    height: Kirigami.Units.gridUnit * 2
    z: 1

    gradient: Gradient {
        GradientStop {
            position: 0
            color: Qt.alpha(Kirigami.Theme.backgroundColor, 0)
        }

        GradientStop {
            position: 0.7
            color: Kirigami.Theme.backgroundColor
        }
    }

    // Only the arrow, since the entries under the fade are visible and take their own clicks.
    MouseArea {
        anchors.fill: arrow

        onClicked: more.list.contentY = Math.min(more.list.contentHeight - more.list.height, more.list.contentY + more.list.height - more.height)
    }

    Kirigami.Icon {
        id: arrow

        objectName: "moreBelowArrow"
        source: "go-down"
        width: Kirigami.Units.iconSizes.small
        height: width

        anchors {
            horizontalCenter: parent.horizontalCenter
            bottom: parent.bottom
        }
    }

    anchors {
        left: parent.left
        right: parent.right
        bottom: parent.bottom
    }
}
