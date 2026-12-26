pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

// A program prints what it wants, so the lines stay plain text.
ColumnLayout {
    id: unitLog

    required property var log
    readonly property string text: unitLog.log.text ?? ""

    function problem(): string {
        switch (unitLog.log.state) {
        case "no_access":
            return qsTr("Your user may not read the log of system services. Add the group \"systemd-journal\" to the option users.users.<name>.extraGroups, switch and log in again.");
        case "failed":
            return unitLog.log.error;
        default:
            return "";
        }
    }

    spacing: Kirigami.Units.smallSpacing

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        Controls.Label {
            objectName: "unitLogTitle"
            Layout.fillWidth: true
            text: unitLog.log.state === "reading" ? qsTr("Reading the log…") : unitLog.log.state === "ready" && unitLog.text.length === 0 ? qsTr("The log is empty.") : qsTr("Log")
            font.bold: true
            elide: Text.ElideRight
        }

        Controls.ToolButton {
            objectName: "unitLogCopy"
            visible: unitLog.text.length > 0
            text: qsTr("Copy")
            icon.name: "edit-copy"

            onClicked: clipboard.copyText(unitLog.text)
        }
    }

    Controls.Label {
        objectName: "unitLogProblem"
        Layout.fillWidth: true
        visible: text.length > 0
        textFormat: Text.PlainText
        text: unitLog.problem()
        color: Kirigami.Theme.negativeTextColor
        wrapMode: Text.Wrap
    }

    Controls.Label {
        objectName: "unitLogCut"
        Layout.fillWidth: true
        visible: unitLog.log.cut === true
        text: qsTr("Only the newest 256 KiB are shown.")
        color: Kirigami.Theme.neutralTextColor
        wrapMode: Text.Wrap
    }

    // A long log scrolls in its own area, so the rows below stay near.
    Controls.ScrollView {
        id: view

        readonly property Flickable flickable: view.contentItem as Flickable
        // Whether the newest line stays in view. Scrolling up ends it.
        property bool following: true

        function stick(): void {
            if (view.following)
                view.flickable.contentY = Math.max(0, view.flickable.contentHeight - view.flickable.height);
        }

        Layout.fillWidth: true
        Layout.preferredHeight: Math.min(block.implicitHeight, Kirigami.Units.gridUnit * 20)
        visible: unitLog.text.length > 0
        contentWidth: view.availableWidth

        CodeBlock {
            id: block

            objectName: "unitLogText"
            width: view.availableWidth
            highlightNix: false
            text: unitLog.text

            onHeightChanged: Qt.callLater(view.stick)
        }

        Connections {
            function onContentYChanged(): void {
                view.following = view.flickable.contentY + view.flickable.height >= view.flickable.contentHeight - 1;
            }

            target: view.flickable
        }
    }

    Clipboard {
        id: clipboard
    }
}
