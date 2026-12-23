pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

ColumnLayout {
    id: reference

    required property var app
    required property var info
    readonly property bool hasDefault: reference.info.default !== undefined && reference.info.default !== null
    readonly property bool hasExample: reference.info.example !== undefined && reference.info.example !== null
    readonly property var declarations: reference.info.declarations || []

    // An empty group would still add spacing in the page's column.
    visible: reference.hasDefault || reference.hasExample || reference.declarations.length > 0
    spacing: Kirigami.Units.largeSpacing

    SectionHeading {
        visible: reference.hasDefault
        text: qsTr("Default")
    }

    CodeBlock {
        Layout.fillWidth: true
        themeName: reference.app.highlightTheme
        visible: reference.hasDefault
        text: reference.info.default || ""
    }

    SectionHeading {
        visible: reference.hasExample
        text: qsTr("Example")
    }

    CodeBlock {
        Layout.fillWidth: true
        themeName: reference.app.highlightTheme
        visible: reference.hasExample
        text: reference.info.example || ""
    }

    SectionHeading {
        visible: reference.declarations.length > 0
        text: qsTr("Declared In")
    }

    Repeater {
        model: reference.declarations

        delegate: LinkLabel {
            id: declaration

            required property string modelData

            url: declaration.modelData.startsWith("nixos/") || declaration.modelData.startsWith("pkgs/") ? "https://github.com/NixOS/nixpkgs/blob/master/" + declaration.modelData : ""
            Layout.fillWidth: true
            text: declaration.url.length > 0 ? Helpers.link(declaration.url, declaration.modelData) : declaration.modelData
            textFormat: declaration.url.length > 0 ? Text.StyledText : Text.PlainText
            font.family: Kirigami.Theme.fixedWidthFont.family

            onLinkActivated: link => reference.app.openExternal(link)
        }
    }
}
