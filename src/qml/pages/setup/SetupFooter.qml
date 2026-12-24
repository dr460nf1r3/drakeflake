pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts

import "../../components"
import "steps.js" as Steps

Controls.ToolBar {
    id: footer

    required property int step
    required property bool canContinue
    required property bool canUseFlake
    required property bool imported
    // The first start has nothing to go back to.
    required property bool canCancel

    signal back
    signal useFlake
    signal next
    signal finish
    signal cancel

    function activate(): bool {
        for (const button of [useFlakeButton, nextButton, finishButton]) {
            if (button.visible && button.enabled && button.highlighted) {
                button.click();
                return true;
            }
        }

        return false;
    }

    contentItem: RowLayout {
        LabelButton {
            visible: footer.step > Steps.requirements
            text: qsTr("Back")
            icon.name: "go-previous"

            onClicked: footer.back()
        }

        Item {
            Layout.fillWidth: true
        }

        LabelButton {
            objectName: "setupCancel"
            visible: footer.canCancel && footer.step < Steps.importing
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onClicked: footer.cancel()
        }

        Controls.Button {
            visible: footer.step === Steps.importing && !footer.imported
            text: qsTr("Finish Later")
            flat: true

            onClicked: footer.finish()
        }

        LabelButton {
            id: useFlakeButton

            visible: footer.step === Steps.system && footer.canUseFlake
            text: qsTr("Use This Flake")
            icon.name: "dialog-ok-apply"
            highlighted: true

            onClicked: footer.useFlake()
        }

        LabelButton {
            id: nextButton

            visible: footer.step < Steps.importing
            text: qsTr("Next")
            icon.name: "go-next"
            highlighted: footer.step === Steps.requirements || footer.canContinue
            enabled: footer.step === Steps.requirements || footer.canContinue

            onClicked: footer.next()
        }

        LabelButton {
            id: finishButton

            visible: footer.step === Steps.importing
            text: qsTr("Finish")
            icon.name: "dialog-ok-apply"
            highlighted: true
            enabled: footer.imported

            onClicked: footer.finish()
        }
    }
}
