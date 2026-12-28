pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

SettingsSection {
    id: section

    required property var settingsModel
    required property bool macos
    readonly property var tray: section.settingsModel.tray_settings
    readonly property real labelWidth: Math.max(trayLabel.implicitWidth, updatesLabel.implicitWidth, remoteLabel.implicitWidth, watchLabel.implicitWidth, reportsLabel.implicitWidth)
    property string intervalError: ""
    property bool trayRuns: false

    function setInterval(name: string, value: int): void {
        section.intervalError = section.settingsModel.set_tray_interval(name, value);
    }

    // The tray is a program of its own and tells nobody when it starts or quits.
    Timer {
        interval: 1000
        repeat: true
        running: section.visible
        triggeredOnStart: true

        onTriggered: section.trayRuns = section.settingsModel.tray_running()
    }

    SectionHeading {
        Layout.columnSpan: section.columns
        Layout.topMargin: 0
        text: qsTr("Update Notifications")
    }

    FieldLabel {
        id: trayLabel

        Layout.minimumWidth: section.labelColumnWidth
        text: section.macos ? qsTr("Menu bar icon:") : qsTr("Tray icon:")
    }

    ColumnLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        CheckBox {
            id: trayBox

            text: qsTr("Start at login")
            checked: section.settingsModel.tray_autostart

            onToggled: section.settingsModel.set_tray_autostart(trayBox.checked)
        }

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: section.macos ? qsTr("A small menu bar icon (not the whole app) checks your flake inputs and this machine, and notifies you when something needs doing.") : qsTr("A small tray icon (not the whole app) checks your flake inputs and this machine, and notifies you when something needs doing.")
        }

        LabelButton {
            objectName: "trayStart"
            enabled: !section.trayRuns
            text: section.trayRuns ? qsTr("Running") : qsTr("Start It Now")
            icon.name: section.trayRuns ? "dialog-ok-apply" : "media-playback-start"

            onClicked: section.settingsModel.start_tray()
        }
    }

    FieldLabel {
        id: updatesLabel

        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Updates:")
    }

    RowLayout {
        spacing: Kirigami.Units.smallSpacing

        CheckBox {
            id: updatesBox

            objectName: "trayUpdates"
            text: qsTr("Check the flake inputs at this interval:")
            checked: section.tray.updates

            onToggled: section.settingsModel.set_tray_report("updates", updatesBox.checked)
        }

        Controls.SpinBox {
            id: hoursBox

            objectName: "trayHours"
            enabled: updatesBox.checked || remoteBox.checked
            from: 1
            to: 168
            value: section.tray.check_hours
            editable: true
            textFromValue: (value, locale) => value === 1 ? qsTr("1 hour") : qsTr("%1 hours").arg(value)
            valueFromText: (text, locale) => Helpers.leadingNumber(text, hoursBox.value)
            Accessible.name: updatesBox.text

            validator: RegularExpressionValidator {
                regularExpression: /\d{1,3}\D*/
            }

            onValueModified: section.setInterval("check_hours", hoursBox.value)
        }
    }

    FieldLabel {
        id: remoteLabel

        Layout.alignment: Qt.AlignTop
        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Git remote:")
    }

    ColumnLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        CheckBox {
            id: remoteBox

            objectName: "trayRemote"
            text: qsTr("Check the git remote at the same interval")
            checked: section.tray.remote === true

            onToggled: section.settingsModel.set_tray_report("remote", remoteBox.checked)
        }

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: qsTr("Fetches the remote branch of the flake and reports new commits. Nothing is pulled.")
        }
    }

    FieldLabel {
        id: watchLabel

        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Flake changes:")
    }

    CheckBox {
        id: watchBox

        text: qsTr("Evaluate the flake in the background when its files change")
        checked: section.tray.watch_flake === true

        onToggled: section.settingsModel.set_tray_report("watch_flake", watchBox.checked)
    }

    FieldLabel {
        id: reportsLabel

        Layout.alignment: Qt.AlignTop
        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Also report:")
    }

    ColumnLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        Repeater {
            model: [
                {
                    name: "restart",
                    label: qsTr("A restart is needed for a new kernel")
                },
                {
                    name: "failed_services",
                    label: qsTr("System services that failed")
                },
                {
                    name: "low_space",
                    label: qsTr("Little disk space left for Nix")
                },
                {
                    name: "staged",
                    label: qsTr("Changes staged here and not applied")
                },
                {
                    name: "older_start",
                    label: qsTr("An older generation than the default one was started")
                },
                {
                    name: "new_generation",
                    label: qsTr("The system was changed outside DrakeFlake")
                },
                {
                    name: "old_generations",
                    label: qsTr("Many old generations to clean up")
                },
                {
                    name: "vulnerabilities",
                    label: qsTr("New vulnerabilities, from one check a day")
                },
                {
                    name: "upgrade",
                    label: qsTr("Renamed or removed options, from one check a day")
                }
            ]

            delegate: CheckBox {
                id: reportBox

                required property var modelData

                text: reportBox.modelData.label
                checked: section.tray[reportBox.modelData.name] === true

                onToggled: section.settingsModel.set_tray_report(reportBox.modelData.name, reportBox.checked)
            }
        }

        RowLayout {
            spacing: Kirigami.Units.smallSpacing

            Controls.Label {
                id: minutesLabel

                text: qsTr("Check this machine at this interval:")
            }

            Controls.SpinBox {
                id: minutesBox

                objectName: "trayMinutes"
                from: 1
                to: 60
                value: section.tray.health_minutes
                editable: true
                textFromValue: (value, locale) => value === 1 ? qsTr("1 minute") : qsTr("%1 minutes").arg(value)
                valueFromText: (text, locale) => Helpers.leadingNumber(text, minutesBox.value)
                Accessible.name: minutesLabel.text

                validator: RegularExpressionValidator {
                    regularExpression: /\d{1,3}\D*/
                }

                onValueModified: section.setInterval("health_minutes", minutesBox.value)
            }
        }

        ErrorMessage {
            objectName: "trayIntervalError"
            Layout.fillWidth: true
            problem: section.intervalError
        }
    }
}
