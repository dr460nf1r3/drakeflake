pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

// The options of a nixos-anywhere run that the settings keep as defaults and each node remembers.
GridLayout {
    id: form

    property var value: ({})
    property real labelWidth: 0
    readonly property real labelColumnWidth: Math.max(form.labelWidth, form.ownLabelWidth)
    readonly property real ownLabelWidth: Math.max(phasesLabel.implicitWidth, buildLabel.implicitWidth, hardwareLabel.implicitWidth, flagsLabel.implicitWidth)
    readonly property var allPhases: ["kexec", "disko", "install", "reboot"]
    readonly property var phases: form.value.phases || form.allPhases

    signal edited

    function set(key: string, changed: var): void {
        const next = Object.assign({}, form.value);
        next[key] = changed;
        form.value = next;
        form.edited();
    }

    function setPhase(phase: string, on: bool): void {
        form.set("phases", form.allPhases.filter(each => each === phase ? on : form.phases.includes(each)));
    }

    columns: 2
    columnSpacing: Kirigami.Units.largeSpacing
    rowSpacing: Kirigami.Units.smallSpacing

    FieldLabel {
        id: phasesLabel

        Layout.minimumWidth: form.labelColumnWidth
        text: qsTr("Phases:")
    }

    Flow {
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        Repeater {
            model: [
                {
                    key: "kexec",
                    text: qsTr("Boot the installer (kexec)")
                },
                {
                    key: "disko",
                    text: qsTr("Partition and format (disko)")
                },
                {
                    key: "install",
                    text: qsTr("Install")
                },
                {
                    key: "reboot",
                    text: qsTr("Reboot")
                }
            ]

            delegate: Controls.CheckBox {
                id: phase

                required property var modelData

                objectName: "bootstrapPhase_" + phase.modelData.key
                text: phase.modelData.text
                checked: form.phases.includes(phase.modelData.key)

                onToggled: form.setPhase(phase.modelData.key, phase.checked)
            }
        }
    }

    FieldLabel {
        id: buildLabel

        Layout.minimumWidth: form.labelColumnWidth
        text: qsTr("Build on:")
    }

    FilterPicker {
        objectName: "bootstrapBuildOn"
        Layout.minimumWidth: Kirigami.Units.gridUnit * 14
        options: [
            {
                value: "auto",
                label: qsTr("Where nixos-anywhere decides")
            },
            {
                value: "local",
                label: qsTr("This machine")
            },
            {
                value: "remote",
                label: qsTr("The new node")
            }
        ]
        currentValue: form.value.build_on || "auto"
        purpose: buildLabel.text

        onPicked: chosen => form.set("build_on", chosen)
    }

    FieldLabel {
        id: hardwareLabel

        Layout.minimumWidth: form.labelColumnWidth
        text: qsTr("Hardware config:")
    }

    FilterPicker {
        objectName: "bootstrapHardware"
        Layout.minimumWidth: Kirigami.Units.gridUnit * 14
        options: [
            {
                value: "none",
                label: qsTr("Do not write one")
            },
            {
                value: "nixos_facter",
                label: qsTr("nixos-facter report")
            },
            {
                value: "nixos_generate_config",
                label: qsTr("nixos-generate-config file")
            }
        ]
        currentValue: form.value.hardware_config || "none"
        purpose: hardwareLabel.text

        onPicked: chosen => form.set("hardware_config", chosen)
    }

    FieldLabel {
        id: flagsLabel

        Layout.minimumWidth: form.labelColumnWidth
        text: qsTr("Options:")
    }

    Flow {
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        Repeater {
            model: [
                {
                    key: "copy_host_keys",
                    text: qsTr("Keep the SSH host keys"),
                    fallback: true
                },
                {
                    key: "substitute_on_destination",
                    text: qsTr("Use substitutes on the node"),
                    fallback: true
                },
                {
                    key: "print_build_logs",
                    text: qsTr("Print build logs"),
                    fallback: false
                },
                {
                    key: "show_trace",
                    text: qsTr("Show trace"),
                    fallback: false
                },
                {
                    key: "debug",
                    text: qsTr("Debug output"),
                    fallback: false
                }
            ]

            delegate: Controls.CheckBox {
                id: flag

                required property var modelData

                objectName: "bootstrap_" + flag.modelData.key
                text: flag.modelData.text
                checked: form.value[flag.modelData.key] ?? flag.modelData.fallback

                onToggled: form.set(flag.modelData.key, flag.checked)
            }
        }
    }
}
