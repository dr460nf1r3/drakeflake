pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../fleet"

SettingsSection {
    id: section

    required property var fleetModel
    readonly property var fleet: section.fleetModel.settings
    readonly property real labelWidth: Math.max(refreshLabel.implicitWidth, timeoutLabel.implicitWidth, healthLabel.implicitWidth, logLinesLabel.implicitWidth, sourceLabel.implicitWidth, trayLabel.implicitWidth, anywhereLabel.implicitWidth)
    property string error: ""
    property string deployError: ""
    property string bootstrapError: ""

    function setNumber(name: string, value: int): void {
        section.error = section.fleetModel.set_fleet_number(name, value);
    }

    // The spin boxes show their unit in the field, so typed text may carry it too.
    function leadingNumber(text: string, fallback: int): int {
        const digits = text.match(/\d+/);
        return digits ? parseInt(digits[0], 10) : fallback;
    }

    SectionHeading {
        Layout.columnSpan: 2
        text: qsTr("Fleet")
    }

    FieldLabel {
        id: refreshLabel

        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Status checks:")
    }

    RowLayout {
        spacing: Kirigami.Units.smallSpacing

        ValueComboBox {
            objectName: "fleetRefresh"
            Layout.minimumWidth: Kirigami.Units.gridUnit * 14
            model: [
                {
                    value: "off",
                    text: qsTr("Only when asked")
                },
                {
                    value: "page",
                    text: qsTr("While the Fleet page is open")
                },
                {
                    value: "app",
                    text: qsTr("While DrakeFlake runs")
                },
                {
                    value: "app_tray",
                    text: qsTr("While DrakeFlake or the tray runs")
                }
            ]
            value: section.fleet.status_refresh
            Accessible.name: refreshLabel.text

            onChosen: value => section.error = section.fleetModel.set_status_refresh(value)
        }

        Controls.SpinBox {
            id: minutesBox

            objectName: "fleetMinutes"
            enabled: section.fleet.status_refresh !== "off"
            from: 1
            to: 1440
            value: section.fleet.status_minutes
            editable: true
            textFromValue: (value, locale) => value === 1 ? qsTr("every minute") : qsTr("every %1 minutes").arg(value)
            valueFromText: (text, locale) => section.leadingNumber(text, minutesBox.value)
            Accessible.name: qsTr("Minutes between status checks")

            validator: RegularExpressionValidator {
                regularExpression: /\D*\d{1,4}\D*/
            }

            onValueModified: section.setNumber("status_minutes", minutesBox.value)
        }
    }

    FieldLabel {
        id: timeoutLabel

        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Wait per node:")
    }

    Controls.SpinBox {
        id: timeoutBox

        objectName: "fleetTimeout"
        from: 2
        to: 120
        value: section.fleet.status_timeout
        editable: true
        textFromValue: (value, locale) => qsTr("%1 seconds").arg(value)
        valueFromText: (text, locale) => section.leadingNumber(text, timeoutBox.value)
        Accessible.name: qsTr("Seconds to wait for each node")

        validator: RegularExpressionValidator {
            regularExpression: /\d{1,3}\D*/
        }

        onValueModified: section.setNumber("status_timeout", timeoutBox.value)
    }

    FieldLabel {
        id: healthLabel

        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Wait after a deploy:")
    }

    Controls.SpinBox {
        id: healthBox

        objectName: "fleetHealthTimeout"
        from: 10
        to: 1800
        value: section.fleet.health_timeout
        editable: true
        textFromValue: (value, locale) => qsTr("%1 seconds").arg(value)
        valueFromText: (text, locale) => section.leadingNumber(text, healthBox.value)
        Accessible.name: qsTr("Seconds to wait for a node that is offline or still starting after a deploy")

        validator: RegularExpressionValidator {
            regularExpression: /\d{1,4}\D*/
        }

        onValueModified: section.setNumber("health_timeout", healthBox.value)
    }

    FieldLabel {
        id: logLinesLabel

        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Unit log:")
    }

    Controls.SpinBox {
        id: logLinesBox

        objectName: "fleetLogLines"
        from: 10
        to: 1000
        value: section.fleet.log_lines
        editable: true
        textFromValue: (value, locale) => qsTr("%1 lines").arg(value)
        valueFromText: (text, locale) => section.leadingNumber(text, logLinesBox.value)
        Accessible.name: qsTr("Journal lines to read when you show the log of a unit")

        validator: RegularExpressionValidator {
            regularExpression: /\d{1,4}\D*/
        }

        onValueModified: section.setNumber("log_lines", logLinesBox.value)
    }

    FieldLabel {
        id: sourceLabel

        Layout.alignment: Qt.AlignTop
        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("colmena:")
    }

    ColumnLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        ValueComboBox {
            objectName: "fleetColmenaSource"
            Layout.minimumWidth: Kirigami.Units.gridUnit * 14
            model: [
                {
                    value: "path",
                    text: qsTr("The colmena in PATH")
                },
                {
                    value: "flake_input",
                    text: qsTr("The colmena input of the flake")
                }
            ]
            value: section.fleet.colmena_source
            Accessible.name: sourceLabel.text

            onChosen: value => section.error = section.fleetModel.set_colmena_source(value)
        }

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: qsTr("The flake input matches the colmena version of the hive. DrakeFlake builds it on first use.")
        }

        Controls.Label {
            objectName: "fleetSettingError"
            Layout.fillWidth: true
            visible: section.error.length > 0
            text: section.error
            textFormat: Text.PlainText
            color: Kirigami.Theme.negativeTextColor
            wrapMode: Text.Wrap
        }
    }

    FieldLabel {
        id: trayLabel

        Layout.alignment: Qt.AlignTop
        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Tray checks:")
    }

    FleetTrayChecks {
        fleetModel: section.fleetModel
    }

    FieldLabel {
        Layout.columnSpan: 2
        Layout.topMargin: Kirigami.Units.largeSpacing
        text: qsTr("Deploy defaults. The deploy sheet starts with these and can change them for one run.")
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }

    DeployOptions {
        id: deployOptions

        objectName: "fleetDeployDefaults"
        Layout.columnSpan: 2
        Layout.fillWidth: true
        labelWidth: section.labelColumnWidth
        value: section.fleet.deploy || {}

        onEdited: section.deployError = section.fleetModel.set_deploy_defaults(deployOptions.sent())
    }

    Controls.Label {
        objectName: "fleetDeployError"
        Layout.columnSpan: 2
        Layout.fillWidth: true
        visible: section.deployError.length > 0
        text: section.deployError
        textFormat: Text.PlainText
        color: Kirigami.Theme.negativeTextColor
        wrapMode: Text.Wrap
    }

    FieldLabel {
        id: anywhereLabel

        Layout.topMargin: Kirigami.Units.largeSpacing
        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("nixos-anywhere:")
    }

    ValueComboBox {
        objectName: "fleetAnywhereSource"
        Layout.topMargin: Kirigami.Units.largeSpacing
        Layout.minimumWidth: Kirigami.Units.gridUnit * 14
        model: [
            {
                value: "path",
                text: qsTr("The nixos-anywhere in PATH")
            },
            {
                value: "flake_input",
                text: qsTr("The nixos-anywhere input of the flake")
            }
        ]
        value: section.fleet.nixos_anywhere_source || "path"
        Accessible.name: anywhereLabel.text

        onChosen: value => section.bootstrapError = section.fleetModel.set_nixos_anywhere_source(value)
    }

    FieldLabel {
        Layout.columnSpan: 2
        Layout.fillWidth: true
        text: qsTr("Install defaults. The install sheet starts with these, and each node of a flake remembers its own.")
        wrapMode: Text.Wrap
    }

    BootstrapOptions {
        id: bootstrapOptions

        objectName: "fleetBootstrapDefaults"
        Layout.columnSpan: 2
        Layout.fillWidth: true
        labelWidth: section.labelColumnWidth
        value: section.fleet.bootstrap || {}

        onEdited: section.bootstrapError = section.fleetModel.set_bootstrap_defaults(bootstrapOptions.value)
    }

    Controls.Label {
        objectName: "fleetBootstrapError"
        Layout.columnSpan: 2
        Layout.fillWidth: true
        visible: section.bootstrapError.length > 0
        text: section.bootstrapError
        textFormat: Text.PlainText
        color: Kirigami.Theme.negativeTextColor
        wrapMode: Text.Wrap
    }
}
