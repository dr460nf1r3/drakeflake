pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../main/glossary.js" as Glossary
import "../main/helpers.js" as Helpers

// A question mark that explains one word of `glossary.js`.
Controls.AbstractButton {
    id: mark

    required property string term
    // Null while the page of the mark is out of the window, since the app keeps its section pages.
    property var app: mark.Controls.ApplicationWindow.window
    readonly property bool shown: mark.app?.settingsModel?.show_terms ?? false
    // The setup assistant covers the page that a link would open.
    readonly property bool covered: mark.app?.setupOpen ?? false
    readonly property var entry: Glossary.find(mark.term)
    readonly property string explanation: Glossary.text(mark.term, mark.app?.systemModel?.kind ?? "")
    // Opened by a click or a key, so it stays open when the pointer leaves.
    property bool pinned: false
    // A page has many marks, and most are never opened.
    readonly property var popup: loader.item

    function open(pinned: bool): void {
        mark.pinned = pinned;
        loader.active = true;
        mark.popup.open();
        if (pinned)
            mark.popup.forceActiveFocus(Qt.PopupFocusReason);
    }

    objectName: "term-" + mark.term
    visible: mark.shown
    // The smallest target WCAG 2.5.8 allows.
    padding: Math.max(0, (24 - mark.icon.width) / 2)
    icon.name: "question"
    icon.width: Kirigami.Units.iconSizes.sizeForLabels
    text: mark.entry.title
    hoverEnabled: true
    focusPolicy: Qt.StrongFocus
    Accessible.name: mark.text
    Accessible.description: mark.explanation

    background: FocusFrame {
        visible: mark.visualFocus
    }
    contentItem: Kirigami.Icon {
        implicitWidth: mark.icon.width
        implicitHeight: mark.icon.width
        source: mark.icon.name
        opacity: mark.hovered || mark.activeFocus ? 1.0 : 0.6
    }

    onClicked: mark.open(true)
    onHoveredChanged: {
        if (mark.hovered)
            opening.restart();
        else
            opening.stop();
    }
    Keys.onReturnPressed: mark.open(true)
    Keys.onEnterPressed: mark.open(true)

    HoverHandler {
        cursorShape: Qt.WhatsThisCursor
    }

    Timer {
        id: opening

        interval: Kirigami.Units.toolTipDelay

        onTriggered: {
            if (!mark.popup?.visible)
                mark.open(false);
        }
    }

    // The pointer needs a moment from the mark to the link in the popup.
    Timer {
        interval: 200
        running: !mark.pinned && !mark.hovered && mark.popup !== null && mark.popup.visible && !mark.popup.hovered

        onTriggered: mark.popup.close()
    }

    Loader {
        id: loader

        active: false

        sourceComponent: Controls.Popup {
            id: popup

            readonly property alias hovered: pointer.hovered
            readonly property alias link: more

            parent: mark
            popupType: Controls.Popup.Item
            y: mark.height
            width: Kirigami.Units.gridUnit * 18
            margins: Kirigami.Units.smallSpacing
            padding: Kirigami.Units.largeSpacing
            focus: mark.pinned
            // Nothing below may open a second one, and the shortcuts of the page stay quiet.
            modal: mark.pinned
            dim: false
            closePolicy: Controls.Popup.CloseOnEscape | Controls.Popup.CloseOnPressOutside

            // The application palette stays light where the theme is dark, so the surface is set here.
            background: Rectangle {
                color: Kirigami.Theme.backgroundColor
                radius: Kirigami.Units.cornerRadius
                border.width: 1
                border.color: Qt.alpha(Kirigami.Theme.textColor, 0.25)
            }
            contentItem: ColumnLayout {
                spacing: Kirigami.Units.smallSpacing

                HoverHandler {
                    id: pointer

                    margin: popup.padding
                }

                Kirigami.Heading {
                    level: 4
                    text: mark.text
                }

                Controls.Label {
                    objectName: "explanation"
                    Layout.fillWidth: true
                    textFormat: Text.PlainText
                    wrapMode: Text.Wrap
                    text: mark.explanation
                }

                LinkLabel {
                    id: more

                    visible: more.url.length > 0 && !mark.covered
                    url: mark.entry.guide ?? ""
                    text: Helpers.link(more.url, qsTr("More in the Guide"))

                    onLinkActivated: {
                        const target = Helpers.guideLink(more.url, "");
                        popup.close();
                        mark.app.showDoc(target.file, target.anchor);
                    }
                }
            }

            onClosed: mark.pinned = false

            Shortcut {
                sequence: "Escape"
                enabled: popup.visible

                onActivated: popup.close()
            }
        }
    }
}
