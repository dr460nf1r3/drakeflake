pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls

// Text around one link. Tab reaches the label, because Qt Quick gives the links inside a text no focus.
Controls.Label {
    id: label

    property string url: ""

    function follow(): void {
        if (label.url.length > 0)
            label.linkActivated(label.url);
    }

    textFormat: Text.StyledText
    wrapMode: Text.WrapAnywhere
    activeFocusOnTab: label.url.length > 0
    Accessible.role: label.url.length > 0 ? Accessible.Link : Accessible.StaticText
    Accessible.name: Accessible.stripHtml(label.text)

    Accessible.onPressAction: label.follow()
    Keys.onReturnPressed: label.follow()
    Keys.onEnterPressed: label.follow()

    HoverHandler {
        cursorShape: label.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor
    }

    FocusFrame {
        objectName: "focusFrame"
        anchors.fill: parent
        visible: label.activeFocus
    }
}
