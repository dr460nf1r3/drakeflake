pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

// FormLayout centres itself on wide pages.
GridLayout {
    id: facts

    required property var app
    required property var meta

    columns: 2
    columnSpacing: Kirigami.Units.largeSpacing
    rowSpacing: Kirigami.Units.smallSpacing

    FieldLabel {
        visible: program.visible
        text: qsTr("Program:")
    }

    Controls.Label {
        id: program

        Layout.fillWidth: true
        visible: !!facts.meta.mainProgram
        text: facts.meta.mainProgram || ""
        textFormat: Text.PlainText
        font.family: Kirigami.Theme.fixedWidthFont.family
        wrapMode: Text.WrapAnywhere
    }

    FieldLabel {
        visible: license.visible
        text: qsTr("License:")
    }

    Controls.Label {
        id: license

        Layout.fillWidth: true
        visible: (facts.meta.licenses || []).length > 0
        text: (facts.meta.licenses || []).join(", ")
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
    }

    FieldLabel {
        visible: homepage.visible
        text: qsTr("Homepage:")
    }

    Controls.Label {
        id: homepage

        Layout.fillWidth: true
        visible: !!facts.meta.homepage
        text: Helpers.link(facts.meta.homepage || "", facts.meta.homepage || "")
        textFormat: Text.StyledText
        wrapMode: Text.WrapAnywhere

        onLinkActivated: link => facts.app.openExternal(link)
    }

    FieldLabel {
        visible: maintainers.visible
        text: qsTr("Maintainers:")
    }

    Controls.Label {
        id: maintainers

        Layout.fillWidth: true
        visible: (facts.meta.maintainers || []).length > 0
        text: (facts.meta.maintainers || []).filter(m => !!m).join(", ")
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
    }

    FieldLabel {
        visible: outputs.visible
        text: qsTr("Outputs:")
    }

    Controls.Label {
        id: outputs

        Layout.fillWidth: true
        visible: (facts.meta.outputs || []).length > 1
        text: (facts.meta.outputs || []).join(", ")
        textFormat: Text.PlainText
        font.family: Kirigami.Theme.fixedWidthFont.family
        wrapMode: Text.Wrap
    }

    FieldLabel {
        visible: definedIn.visible
        text: qsTr("Defined in:")
    }

    Controls.Label {
        id: definedIn

        readonly property string position: (facts.meta.position || "").replace(/:(\d+)$/, "#L$1")

        Layout.fillWidth: true
        visible: definedIn.position.length > 0
        text: Helpers.link("https://github.com/NixOS/nixpkgs/blob/master/" + definedIn.position, facts.meta.position || "")
        textFormat: Text.StyledText
        wrapMode: Text.WrapAnywhere
        font.family: Kirigami.Theme.fixedWidthFont.family

        onLinkActivated: link => facts.app.openExternal(link)
    }
}
