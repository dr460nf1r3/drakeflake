pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/kinds.js" as Kinds

ColumnLayout {
    id: picker

    required property string scopeHost
    required property string currentHost
    required property string hostState

    signal picked(string host)

    spacing: Kirigami.Units.smallSpacing

    FilterPicker {
        objectName: "scopeBox"
        Layout.minimumWidth: Kirigami.Units.gridUnit * 12
        options: [
            {
                value: "",
                label: qsTr("All hosts that import the file")
            },
            {
                value: picker.scopeHost || picker.currentHost,
                label: picker.scopeHost.length > 0 ? qsTr("Only %1").arg(picker.scopeHost) : picker.currentHost.length > 0 ? qsTr("Only this host (%1)").arg(picker.currentHost) : qsTr("Only this host")
            }
        ]
        currentValue: picker.scopeHost
        purpose: qsTr("Applies to")
        enabled: picker.scopeHost.length > 0 || picker.currentHost.length > 0

        onPicked: host => picker.picked(host)
    }

    Controls.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: {
            if (picker.scopeHost.length > 0)
                return qsTr("Written under lib.mkIf (config.networking.hostName == \"%1\"): other hosts importing the file ignore it.").arg(picker.scopeHost);
            if (picker.currentHost.length > 0)
                return qsTr("Every host that imports the generated file gets this setting.");
            if (picker.hostState === Kinds.valueLoading)
                return qsTr("Evaluating networking.hostName to offer \"only this host\"…");
            return qsTr("\"Only this host\" needs the evaluated networking.hostName of this system, which is not known.");
        }
    }
}
