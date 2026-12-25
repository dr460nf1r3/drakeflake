pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: paste

    required property var app
    required property string lines

    spacing: Kirigami.Units.smallSpacing

    CodeBlock {
        Layout.fillWidth: true
        themeName: paste.app.highlightTheme
        text: paste.lines
    }

    LabelButton {
        text: qsTr("Copy")
        icon.name: "edit-copy"

        onClicked: clipboard.copyText(paste.lines)
    }

    Clipboard {
        id: clipboard
    }
}
