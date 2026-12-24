pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: tips

    required property var pins
    required property bool severalSystems
    readonly property var hardware: tips.pins.hardware
    readonly property var modules: tips.pins.modules
    readonly property bool searching: tips.pins.job === "modules"

    signal stageRequested(string name)

    visible: tips.hardware !== null && tips.hardware.wantsModule
    spacing: Kirigami.Units.largeSpacing

    SectionHeading {
        text: qsTr("Your Hardware")
    }

    Controls.Label {
        objectName: "hardwareName"
        Layout.fillWidth: true
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        opacity: 0.75
        text: tips.hardware ? qsTr("This is a %1. The nixos-hardware project has modules with fixes and settings for single models. The model is only compared on this computer.").arg(tips.hardware.name) : ""
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        LabelButton {
            objectName: "findModules"
            text: qsTr("Find Modules")
            icon.name: "search"
            enabled: tips.pins.job.length === 0

            onClicked: tips.pins.find_modules()
        }

        LabelButton {
            visible: tips.searching
            text: qsTr("Cancel")
            icon.name: "process-stop"

            onClicked: tips.pins.cancel()
        }

        Controls.BusyIndicator {
            Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
            Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
            visible: tips.searching
            running: visible
        }
    }

    ErrorMessage {
        objectName: "hardwareError"
        Layout.fillWidth: true
        problem: tips.pins.failed === "modules" ? tips.pins.error : ""
    }

    Controls.Label {
        objectName: "hardwareResult"
        Layout.fillWidth: true
        visible: tips.modules !== null
        wrapMode: Text.Wrap
        text: {
            if (tips.modules === null)
                return "";

            if (tips.modules.length === 0)
                return qsTr("No module is made for this model.");

            const pick = tips.modules.length === 1 ? qsTr("One module fits. Check that it names your model.") : qsTr("Several modules fit. Pick the one for your model.");
            return tips.severalSystems ? pick + " " + qsTr("It applies to every system that imports the generated file.") : pick;
        }
    }

    Repeater {
        model: tips.modules ?? []

        delegate: RowLayout {
            id: candidate

            required property string modelData

            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Controls.Label {
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.WrapAnywhere
                font.family: Kirigami.Theme.fixedWidthFont.family
                text: candidate.modelData
            }

            LabelButton {
                objectName: "stageModule"
                text: qsTr("Stage")
                icon.name: "list-add"

                onClicked: tips.stageRequested(candidate.modelData)
            }
        }
    }
}
