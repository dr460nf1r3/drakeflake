pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

SettingsSection {
    id: section

    required property var pullsModel
    readonly property var settings: section.pullsModel.settings
    readonly property real labelWidth: checkLabel.implicitWidth
    property string error: ""

    SectionHeading {
        Layout.columnSpan: section.columns
        text: qsTr("Pull Requests")
    }

    FieldLabel {
        id: checkLabel

        Layout.alignment: Qt.AlignTop
        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Check GitHub:")
    }

    ColumnLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            FilterPicker {
                id: checkPicker

                objectName: "pullsCheck"
                width: Math.max(checkPicker.implicitWidth, Kirigami.Units.gridUnit * 14)
                options: [
                    {
                        value: "off",
                        label: qsTr("Only when asked")
                    },
                    {
                        value: "app",
                        label: qsTr("While DrakeFlake runs")
                    },
                    {
                        value: "app_tray",
                        label: qsTr("While DrakeFlake or the tray runs")
                    }
                ]
                currentValue: section.settings.check
                purpose: checkLabel.text

                onPicked: value => section.error = section.pullsModel.set_check(value)
            }

            Controls.SpinBox {
                id: minutesBox

                objectName: "pullsMinutes"
                enabled: section.settings.check !== "off"
                from: 15
                to: 1440
                stepSize: 15
                value: section.settings.check_minutes
                editable: true
                textFromValue: (value, locale) => qsTr("every %1 minutes").arg(value)
                valueFromText: (text, locale) => {
                    const digits = text.match(/\d+/);
                    return digits ? parseInt(digits[0], 10) : minutesBox.value;
                }
                Accessible.name: qsTr("Minutes between checks of the pull requests")

                validator: RegularExpressionValidator {
                    regularExpression: /\D*\d{1,4}\D*/
                }

                onValueModified: section.error = section.pullsModel.set_check_minutes(minutesBox.value)
            }
        }

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: qsTr("Nothing is sent to GitHub while no pull request is tracked.")
        }

        Controls.CheckBox {
            id: loginBox

            objectName: "pullsLogin"
            checked: section.settings.github_login
            text: qsTr("Use the login of the GitHub CLI")

            onToggled: section.pullsModel.set_github_login(loginBox.checked)
        }

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: qsTr("Raises the limit from 60 to 5000 requests an hour. Each check reads the token with “gh auth token” and does not store it.")
        }

        ErrorMessage {
            objectName: "pullsSettingError"
            Layout.fillWidth: true
            problem: section.error
        }
    }
}
