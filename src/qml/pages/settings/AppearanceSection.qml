pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

SettingsSection {
    id: section

    required property var settingsModel
    required property bool macos
    readonly property real labelWidth: blurLabel.implicitWidth

    visible: !section.macos

    SectionHeading {
        Layout.columnSpan: 2
        text: qsTr("Appearance")
    }

    FieldLabel {
        id: blurLabel

        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Blurred background:")
    }

    ColumnLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        FilterPicker {
            purpose: blurLabel.text
            Layout.minimumWidth: Kirigami.Units.gridUnit * 14
            options: [
                {
                    value: "auto",
                    label: qsTr("Automatic (blur on Wayland)")
                },
                {
                    value: "on",
                    label: qsTr("On")
                },
                {
                    value: "off",
                    label: qsTr("Off")
                }
            ]
            currentValue: section.settingsModel.blur

            onPicked: value => blurError.problem = section.settingsModel.set_blur(value)
        }

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            textFormat: Text.PlainText
            text: section.settingsModel.blur_env().length > 0 ? qsTr("DRAKEFLAKE_BLUR=%1 overrides this choice.").arg(section.settingsModel.blur_env()) : section.settingsModel.blur === "auto" ? qsTr("Automatic: the background blurs where the Wayland compositor offers it, and stays solid elsewhere (always on X11).") : section.settingsModel.blur_effective ? qsTr("The blur is on: the compositor blurs the desktop behind the window.") : qsTr("The window stays solid.")
        }

        ErrorMessage {
            id: blurError

            Layout.fillWidth: true
        }
    }
}
