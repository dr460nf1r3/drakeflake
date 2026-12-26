pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

SettingsSection {
    id: section

    required property var settingsModel
    readonly property real labelWidth: logLabel.implicitWidth

    SectionHeading {
        Layout.columnSpan: section.columns
        text: qsTr("Troubleshooting")
    }

    FieldLabel {
        id: logLabel

        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Log detail:")
    }

    ColumnLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        FilterPicker {
            purpose: logLabel.text
            Layout.minimumWidth: Kirigami.Units.gridUnit * 14
            options: [
                {
                    value: "error",
                    label: qsTr("Errors only")
                },
                {
                    value: "warn",
                    label: qsTr("Warnings")
                },
                {
                    value: "info",
                    label: qsTr("Normal (recommended)")
                },
                {
                    value: "debug",
                    label: qsTr("Debug: every command run")
                },
                {
                    value: "trace",
                    label: qsTr("Trace: also full command output")
                }
            ]
            currentValue: section.settingsModel.log_level

            onPicked: value => section.settingsModel.set_log_level(value)
        }

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            textFormat: Text.PlainText
            text: qsTr("Everything the app does is written to %1 (older logs are kept as .1 to .3). Debug messages from the interface itself are added after a restart.").arg(section.settingsModel.log_file())
        }

        RowLayout {
            spacing: Kirigami.Units.smallSpacing

            LabelButton {
                text: qsTr("Open Log")
                icon.name: "document-open"

                onClicked: section.settingsModel.open_log()
            }

            LabelButton {
                text: qsTr("Show Folder")
                icon.name: "document-open-folder"

                onClicked: section.settingsModel.show_log_folder()
            }
        }
    }
}
