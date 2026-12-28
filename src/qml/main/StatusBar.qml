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
    // A page with its own Cancel, since two of them look like two operations.
    property bool pageCancels: false
    required property real contentX
    required property real windowWidth
    property bool clear: false
    property bool reduceMotion: false
    // Kirigami turns the instant animation speed of Plasma into durations of at most 1 ms.
    readonly property bool animationsOff: Kirigami.Units.longDuration <= 1
    readonly property bool working: bar.system.busy || bar.system.running
    readonly property string idleText: {
        if (bar.system.target_error.length > 0)
            return qsTr("No system loaded");
        return [bar.system.host, bar.system.flake].filter(part => part.length > 0).join("  ·  ");
    }

    signal showConsole

    // Always there and equally high, so no page moves when something starts or ends.
    height: Math.max(statusRow.implicitHeight, cancelButton.implicitHeight) + Kirigami.Units.smallSpacing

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
                id: spinner

                objectName: "statusSpinner"
                visible: bar.working
                source: "view-refresh"
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Kirigami.Units.iconSizes.small

                RotationAnimator on rotation {
                    from: 0
                    to: 360
                    duration: 1500
                    loops: Animation.Infinite
                    running: spinner.visible && !bar.reduceMotion && !bar.animationsOff
                }
            }

            Controls.Label {
                objectName: "statusText"
                Layout.fillWidth: true
                elide: Text.ElideRight
                textFormat: Text.PlainText
                opacity: bar.working ? 1 : 0.75
                text: {
                    if (bar.system.running && bar.system.asks_password)
                        return qsTr("Waiting for your password…");
                    if (bar.system.running)
                        return Operations.describe(bar.system.operation).doing;
                    return bar.system.busy ? bar.system.activity.split("\n").join("  ·  ") : bar.idleText;
                }
            }

            LabelButton {
                visible: bar.system.running && !bar.consoleShown
                text: qsTr("Show Console")
                icon.name: "dialog-scripts"
                flat: true

                onClicked: bar.showConsole()
            }

            LabelButton {
                id: cancelButton

                objectName: "cancelOperation"
                visible: bar.system.running && !bar.pageCancels
                text: qsTr("Cancel")
                icon.name: "process-stop"
                flat: true

                onClicked: bar.system.cancel()
            }
        }
    }
}
