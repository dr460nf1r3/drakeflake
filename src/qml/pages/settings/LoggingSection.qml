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
        Layout.columnSpan: 2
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

        ValueComboBox {
            id: logLevelBox

            Layout.minimumWidth: Kirigami.Units.gridUnit * 14
            model: [
                {
                    value: "error",
                    text: qsTr("Errors only")
                },
                {
                    value: "warn",
                    text: qsTr("Warnings")
                },
                {
                    value: "info",
                    text: qsTr("Normal (recommended)")
                },
                {
                    value: "debug",
                    text: qsTr("Debug: every command run")
                },
                {
                    value: "trace",
                    text: qsTr("Trace: also full command output")
                }
            ]
            value: section.settingsModel.log_level

            onChosen: value => section.settingsModel.set_log_level(value)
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
                text: qsTr("Open log")
                icon.name: "document-open"

                onClicked: section.settingsModel.open_log()
            }

            LabelButton {
                text: qsTr("Show folder")
                icon.name: "document-open-folder"

                onClicked: section.settingsModel.show_log_folder()
            }
        }
    }
}
