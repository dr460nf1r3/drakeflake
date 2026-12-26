pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

// Which settings made the unit.
ColumnLayout {
    id: origin

    // `null` until the configuration was read.
    required property var found
    required property bool ofUser

    signal optionRequested(string name)
    signal definitionRequested(string name, string parentName)
    signal fileRequested(string file, int line)

    function explanation(): string {
        switch (origin.found?.source) {
        case undefined:
            return qsTr("Looking for the settings…");
        case "systemd":
            return qsTr("This is a part of systemd itself. No option of your configuration defines it.");
        case "package":
            return qsTr("The package %1 brings this unit.").arg(origin.found.package);
        case "configuration":
            return origin.found.settings.length > 0 ? qsTr("These options are declared in the same module as the unit:") : "";
        default:
            return qsTr("Your configuration does not define this unit. Something else made it, or a change is not switched to yet.");
        }
    }

    spacing: Kirigami.Units.smallSpacing

    Controls.Label {
        text: qsTr("Settings")
        font.bold: true
    }

    Repeater {
        model: origin.found?.places ?? []

        delegate: Kirigami.LinkButton {
            required property var modelData

            objectName: "unitPlace"
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignLeft
            elide: Text.ElideMiddle
            textFormat: Text.PlainText
            text: qsTr("Set in %1, line %2").arg(modelData.display).arg(modelData.line)

            onClicked: origin.fileRequested(modelData.file, modelData.line)
        }
    }

    Controls.Label {
        objectName: "unitOriginText"
        Layout.fillWidth: true
        visible: text.length > 0
        textFormat: Text.PlainText
        text: origin.explanation()
        wrapMode: Text.Wrap
    }

    Repeater {
        model: origin.found?.settings ?? []

        delegate: RowLayout {
            id: setting

            required property var modelData

            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Kirigami.LinkButton {
                objectName: "unitSetting"
                Layout.maximumWidth: origin.width - onTag.width - Kirigami.Units.largeSpacing
                elide: Text.ElideMiddle
                textFormat: Text.PlainText
                text: setting.modelData.name

                onClicked: origin.optionRequested(setting.modelData.name)
            }

            Tag {
                id: onTag

                objectName: "unitSettingOn"
                visible: setting.modelData.on !== null
                text: setting.modelData.on === true ? qsTr("On") : qsTr("Off")
                tone: setting.modelData.on === true ? "positive" : "neutral"
            }
        }
    }

    Controls.Label {
        objectName: "unitMoreSettings"
        Layout.fillWidth: true
        visible: (origin.found?.more ?? 0) > 0
        text: qsTr("More options in this module: %1").arg(origin.found?.more ?? 0)
        opacity: 0.75
        wrapMode: Text.Wrap
    }

    Kirigami.LinkButton {
        objectName: "unitDefinition"
        Layout.fillWidth: true
        visible: (origin.found?.option ?? "").length > 0
        horizontalAlignment: Text.AlignLeft
        elide: Text.ElideMiddle
        textFormat: Text.PlainText
        text: qsTr("Change the unit itself: %1").arg(origin.found?.option ?? "")

        onClicked: origin.definitionRequested(origin.found.option, origin.found.parent)
    }

    Kirigami.LinkButton {
        objectName: "unitPackages"
        visible: origin.found?.source === "package" && !origin.ofUser

        // drakeflake-lint: allow(no-untranslated-text) The name of an option.
        text: "systemd.packages"

        onClicked: origin.optionRequested("systemd.packages")
    }
}
