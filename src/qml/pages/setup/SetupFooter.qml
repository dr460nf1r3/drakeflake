pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "steps.js" as Steps

Controls.ToolBar {
    id: footer

    required property int step
    required property bool canContinue
    required property bool canUseFlake
    // Why the highlighted button is off, or an empty text.
    property string reason: ""
    required property bool imported
    // The first start has nothing to go back to.
    required property bool canCancel

    // The buttons that take each other's place are equally wide, so none moves under the pointer.
    readonly property real stepWidth: Math.max(useFlakeButton.implicitWidth, nextButton.implicitWidth, finishButton.implicitWidth)
    readonly property real sideSpace: Math.max(Kirigami.Units.largeSpacing, (footer.width - Kirigami.Units.gridUnit * 46) / 2)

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

    // The buttons end where the card above ends.
    leftPadding: footer.sideSpace
    rightPadding: footer.sideSpace

    contentItem: RowLayout {
        spacing: Kirigami.Units.smallSpacing

        LabelButton {
            visible: footer.step > Steps.requirements
            text: qsTr("Back")
            icon.name: "go-previous"

            onClicked: footer.back()
        }

        Controls.Label {
            objectName: "setupReason"
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
            text: footer.reason
            textFormat: Text.PlainText
            horizontalAlignment: Text.AlignRight
            wrapMode: Text.Wrap
            opacity: 0.75
        }

        LabelButton {
            objectName: "setupCancel"
            visible: footer.canCancel && footer.step < Steps.importing
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onClicked: footer.cancel()
        }

        LabelButton {
            visible: footer.step === Steps.importing && !footer.imported
            text: qsTr("Finish Later")
            icon.name: "chronometer"

            onClicked: footer.finish()
        }

        LabelButton {
            id: useFlakeButton

            objectName: "setupUseFlake"
            Layout.preferredWidth: footer.stepWidth
            visible: footer.step === Steps.system && footer.canUseFlake
            text: qsTr("Use This Flake")
            icon.name: "dialog-ok-apply"
            highlighted: true

            onClicked: {
                afterUse.restart();
                footer.useFlake();
            }
        }

        LabelButton {
            id: nextButton

            objectName: "setupNext"
            Layout.preferredWidth: footer.stepWidth
            visible: footer.step < Steps.importing && !useFlakeButton.visible
            text: qsTr("Next")
            icon.name: "go-next"
            highlighted: footer.step === Steps.requirements || footer.canContinue
            enabled: footer.step === Steps.requirements || footer.canContinue

            onClicked: {
                if (!afterUse.running)
                    footer.next();
            }
        }

        LabelButton {
            id: finishButton

            Layout.preferredWidth: footer.stepWidth
            visible: footer.step === Steps.importing
            text: qsTr("Finish")
            icon.name: "dialog-ok-apply"
            highlighted: true
            enabled: footer.imported

            onClicked: footer.finish()
        }
    }

    // Next takes the place of Use This Flake, so the second click of a double click would land on it.
    Timer {
        id: afterUse

        interval: Application.styleHints.mouseDoubleClickInterval
    }
}
