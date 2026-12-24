pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

Kirigami.Dialog {
    id: sheet

    property var generation: ({})
    property bool busy: false
    readonly property string running: sheet.generation.running_specialisation || ""
    // Empty for the generation without a specialisation.
    property string chosen: ""

    signal confirmed(int id, string action)

    function show(generation: var, name: string): void {
        sheet.generation = generation;
        sheet.chosen = name;
        sheet.open();
    }

    function label(name: string): string {
        const text = name.length > 0 ? name : qsTr("Normal");
        return name === sheet.running ? qsTr("%1 (running)").arg(text) : text;
    }

    objectName: "specialisationSheet"
    title: qsTr("Switch Specialisation")
    preferredWidth: Kirigami.Units.gridUnit * 28
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    // No button is the default, so Enter never switches.
    customFooterActions: [
        Kirigami.Action {
            objectName: "specialisationSwitch"
            text: qsTr("Switch")
            icon.name: "system-switch-user"
            enabled: !sheet.busy && sheet.chosen !== sheet.running

            onTriggered: {
                sheet.close();
                sheet.confirmed(sheet.generation.id, sheet.chosen.length > 0 ? "specialisation:" + sheet.chosen : "test");
            }
        },
        Kirigami.Action {
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: sheet.close()
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Controls.Label {
            Layout.fillWidth: true
            Layout.preferredWidth: Kirigami.Units.gridUnit * 28
            wrapMode: Text.Wrap
            text: qsTr("A specialisation is a named variant of the system that was built with the generation. Normal is the generation without one.")
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            FieldLabel {
                text: qsTr("Switch to:")
            }

            FilterPicker {
                objectName: "specialisationBox"
                Layout.fillWidth: true
                options: [""].concat(sheet.generation.specialisations || []).map(name => ({
                            value: name,
                            label: sheet.label(name)
                        }))
                currentValue: sheet.chosen
                purpose: qsTr("Switch to")

                onPicked: value => sheet.chosen = value
            }
        }

        Controls.Label {
            Layout.fillWidth: true
            Layout.preferredWidth: Kirigami.Units.gridUnit * 28
            wrapMode: Text.Wrap
            text: qsTr("It runs now and lasts until the next reboot. The default at boot stays the same. Services that differ restart.")
        }
    }
}
