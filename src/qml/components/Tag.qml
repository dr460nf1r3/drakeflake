pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../main/helpers.js" as Helpers

Rectangle {
    id: tag

    property alias text: label.text
    property string tone: "neutral"
    // A word of `glossary.js` to explain behind the text.
    property string term: ""
    readonly property real markWidth: (mark.item as Term)?.shown ? mark.width : 0
    readonly property color toneColor: {
        switch (tag.tone) {
        case "positive":
            return Kirigami.Theme.positiveTextColor;
        case "warning":
            return Kirigami.Theme.neutralTextColor;
        case "negative":
            return Kirigami.Theme.negativeTextColor;
        case "info":
            return Kirigami.Theme.linkColor;
        default:
            return Kirigami.Theme.disabledTextColor;
        }
    }

    implicitWidth: label.implicitWidth + tag.markWidth + Kirigami.Units.largeSpacing * 1.5
    width: tag.parent ? Math.min(tag.implicitWidth, tag.parent.width) : tag.implicitWidth
    implicitHeight: label.implicitHeight + Kirigami.Units.smallSpacing
    radius: tag.height / 2
    color: Qt.alpha(tag.toneColor, 0.15)
    border.width: 1
    border.color: Qt.alpha(tag.toneColor, 0.5)
    Controls.ToolTip.visible: hover.hovered && label.truncated
    Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
    Controls.ToolTip.text: Helpers.richText(label.text)

    HoverHandler {
        id: hover

        objectName: "hover"
    }

    Controls.Label {
        id: label

        horizontalAlignment: Text.AlignHCenter
        color: Kirigami.Theme.textColor
        font: Kirigami.Theme.smallFont
        elide: Text.ElideRight
        textFormat: Text.PlainText

        anchors {
            left: parent.left
            right: parent.right
            verticalCenter: parent.verticalCenter
            leftMargin: Kirigami.Units.largeSpacing * 0.75
            rightMargin: tag.markWidth + Kirigami.Units.largeSpacing * 0.75
        }
    }

    Loader {
        id: mark

        active: tag.term.length > 0

        sourceComponent: Term {
            term: tag.term
        }

        anchors {
            right: parent.right
            rightMargin: Kirigami.Units.smallSpacing
            verticalCenter: parent.verticalCenter
        }
    }
}
