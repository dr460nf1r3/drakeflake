pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts

import "../../components"

SettingsSection {
    id: section

    required property var settingsModel
    readonly property real labelWidth: pluginLabel.implicitWidth
    readonly property bool installed: section.settingsModel.krunner_installed()

    SectionHeading {
        Layout.columnSpan: section.columns
        text: qsTr("KRunner")
    }

    FieldLabel {
        id: pluginLabel

        Layout.alignment: Qt.AlignTop
        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("KRunner plugin:")
    }

    Controls.Label {
        objectName: "krunnerState"
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        text: section.installed ? qsTr("Installed. Type “nix firefox” or “nixopt openssh” in KRunner. Turn it on or off in System Settings → Search → Plasma Search.") : qsTr("Not installed. Add the DrakeFlake package to the packages of your system or your user, then log in again. Turn the plugin on or off in System Settings → Search → Plasma Search.")
    }
}
