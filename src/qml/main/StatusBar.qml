pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "operations.js" as Operations

Item {
    id: bar

    required property var system
    required property bool consoleShown
    required property real contentX
    required property real windowWidth
    property bool clear: false
    property bool reduceMotion: false
    // Kirigami turns the instant animation speed of Plasma into durations of at most 1 ms.
    readonly property bool animationsOff: Kirigami.Units.longDuration <= 1

    signal showConsole

    visible: bar.system.busy || bar.system.running
    height: visible ? statusRow.implicitHeight + Kirigami.Units.smallSpacing * 2 : 0

    Rectangle {
        x: bar.contentX
        width: bar.windowWidth
        height: parent.height
        color: bar.clear ? "transparent" : Kirigami.Theme.backgroundColor

        Kirigami.Separator {
            anchors {
                left: parent.left
                right: parent.right
                top: parent.top
            }
        }

        RowLayout {
            id: statusRow

            spacing: Kirigami.Units.largeSpacing

            anchors {
                fill: parent
                leftMargin: Kirigami.Units.largeSpacing
                rightMargin: Kirigami.Units.largeSpacing
            }

            Kirigami.Icon {
                source: "view-refresh"
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Kirigami.Units.iconSizes.small

                RotationAnimator on rotation {
                    from: 0
                    to: 360
                    duration: 1500
                    loops: Animation.Infinite
                    running: statusRow.visible && !bar.reduceMotion && !bar.animationsOff
                }
            }

            Controls.Label {
                objectName: "statusText"
                Layout.fillWidth: true
                elide: Text.ElideRight
                textFormat: Text.PlainText
                text: bar.system.running ? Operations.describe(bar.system.operation).doing : bar.system.activity.split("\n").join("  ·  ")
            }

            LabelButton {
                visible: bar.system.running && !bar.consoleShown
                text: qsTr("Show Console")
                icon.name: "dialog-scripts"
                flat: true

                onClicked: bar.showConsole()
            }

            LabelButton {
                objectName: "cancelOperation"
                visible: bar.system.running
                text: qsTr("Cancel")
                icon.name: "process-stop"
                flat: true

                onClicked: bar.system.cancel()
            }
        }
    }
}
