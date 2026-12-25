pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/kinds.js" as Kinds

ColumnLayout {
    id: picker

    required property var changes
    required property string specialisation
    required property bool specialisationsAllowed
    // The other specialisations that set this option.
    required property var elsewhere
    required property string scopeHost
    // The settings the choice is for do not agree.
    property bool mixedHosts: false
    required property string currentHost
    required property string hostState
    readonly property string onlyHost: picker.scopeHost || picker.currentHost

    signal picked(string specialisation, string host)

    spacing: Kirigami.Units.smallSpacing

    ScopePicker {
        objectName: "scopeBox"
        Layout.minimumWidth: Kirigami.Units.gridUnit * 12
        changes: picker.changes
        specialisation: picker.specialisation
        specialisationsAllowed: picker.specialisationsAllowed
        general: {
            const all = {
                value: "",
                label: qsTr("All hosts that import the file")
            };
            const only = {
                value: picker.onlyHost,
                label: picker.scopeHost.length > 0 ? qsTr("Only %1").arg(picker.scopeHost) : qsTr("Only this host (%1)").arg(picker.currentHost)
            };
            const mixed = {
                value: "*",
                label: qsTr("Different for each option")
            };
            return [].concat(picker.mixedHosts ? [mixed] : [], [all], picker.onlyHost.length > 0 ? [only] : []);
        }
        generalValue: picker.mixedHosts ? "*" : picker.scopeHost
        purpose: qsTr("Applies to")
        enabled: picker.mixedHosts || picker.onlyHost.length > 0 || picker.specialisationsAllowed

        onGeneralPicked: host => picker.picked("", host)
        onSpecialisationPicked: name => picker.picked(name, "")
    }

    Controls.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: {
            if (picker.specialisation.length > 0)
                return qsTr("A specialisation is a named variant of the system that you can switch to. This value applies only while %1 runs and wins over the normal one. Items of a list are added.").arg(picker.specialisation);
            if (picker.mixedHosts)
                return qsTr("Some options of this entry are saved for one host only. A choice here applies to all of them.");
            if (picker.scopeHost.length > 0)
                return qsTr("Written under lib.mkIf (config.networking.hostName == \"%1\"): other hosts importing the file ignore it.").arg(picker.scopeHost);
            if (picker.currentHost.length > 0)
                return qsTr("Every host that imports the generated file gets this setting.");
            if (picker.hostState === Kinds.valueLoading)
                return qsTr("Evaluating networking.hostName to offer \"only this host\"…");
            return qsTr("\"Only this host\" needs the evaluated networking.hostName of this system, which is not known.");
        }
    }

    Controls.Label {
        objectName: "scopeElsewhere"
        Layout.fillWidth: true
        visible: picker.elsewhere.length > 0
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        font: Kirigami.Theme.smallFont
        color: Kirigami.Theme.linkColor
        text: qsTr("Also set in: %1").arg(picker.elsewhere.join(", "))
    }
}
