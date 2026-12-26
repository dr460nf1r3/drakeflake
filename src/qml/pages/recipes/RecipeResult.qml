pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

// What a setting is now and what it will be.
Kirigami.AbstractCard {
    id: card

    required property var setting
    readonly property bool isPackage: card.setting.kind === "package"

    signal kept(bool on)

    objectName: "result_" + card.setting.name

    contentItem: ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Controls.Label {
                objectName: "resultName"
                Layout.fillWidth: true
                wrapMode: Text.WrapAnywhere
                textFormat: Text.PlainText
                text: card.setting.name
                font.family: Kirigami.Theme.fixedWidthFont.family
            }

            Tag {
                objectName: "resultState"
                tone: {
                    switch (card.setting.state) {
                    case "fits":
                        return "positive";
                    case "expression":
                        return "warning";
                    case "set":
                        return "info";
                    default:
                        return "neutral";
                    }
                }
                text: {
                    switch (card.setting.state) {
                    case "fits":
                        return card.isPackage ? qsTr("already added") : qsTr("already set");
                    case "kept":
                        return qsTr("not changed");
                    case "expression":
                        return qsTr("change by hand");
                    default:
                        return card.isPackage ? qsTr("will be added") : qsTr("will be set");
                    }
                }
            }
        }

        Controls.Label {
            objectName: "resultValues"
            Layout.fillWidth: true
            visible: !card.isPackage
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
            text: {
                const now = card.setting.now.length > 0 ? card.setting.now : qsTr("not set");
                return card.setting.state === "set" ? Helpers.fill(qsTr("Now: %1. Then: %2."), now, card.setting.then) : Helpers.fill(qsTr("Now: %1."), now);
            }
        }

        Controls.Label {
            objectName: "resultFiles"
            Layout.fillWidth: true
            visible: card.setting.files.length > 0
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: Helpers.fill(qsTr("Set in %1"), card.setting.files.join(", "))
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: card.setting.state === "expression"
            wrapMode: Text.Wrap
            text: Helpers.fill(qsTr("This list is an expression in the generated file. Add %1 to it on the page of the option."), card.setting.then)
            textFormat: Text.PlainText
        }

        Controls.CheckBox {
            objectName: "resultKeep"
            visible: card.setting.keepable
            text: qsTr("Keep Mine")
            checked: card.setting.state === "kept"

            onToggled: card.kept(checked)
        }
    }
}
