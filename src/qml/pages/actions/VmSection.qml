pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: section

    // NixOS hosts of the flake, by name.
    required property var hosts
    required property string ownHost
    required property bool busy
    property string picked: ""
    readonly property string host: section.hosts.includes(section.picked) ? section.picked : section.ownHost

    signal startRequested(string host)

    spacing: Kirigami.Units.largeSpacing

    SectionHeading {
        text: qsTr("Try in a VM")
    }

    Controls.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        opacity: 0.75
        textFormat: Text.PlainText
        text: qsTr("Start a system of this flake in a virtual machine, as it is saved now. This machine is not changed. The VM starts with an empty disk each time and has none of your files, passwords or secrets.")
    }

    RowLayout {
        spacing: Kirigami.Units.smallSpacing

        FilterPicker {
            objectName: "vmHost"
            visible: section.hosts.length > 1
            options: section.hosts.map(name => ({
                        value: name,
                        label: name === section.ownHost ? qsTr("%1 (selected system)").arg(name) : name
                    }))
            currentValue: section.host
            purpose: qsTr("System")
            filterPlaceholder: qsTr("Filter systems")

            onPicked: value => section.picked = value
        }

        LabelButton {
            objectName: "vmStart"
            text: qsTr("Build and Start")
            icon.name: "computer"
            enabled: section.host.length > 0 && !section.busy

            onClicked: section.startRequested(section.host)
        }
    }
}
