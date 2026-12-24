pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "origins.js" as Origins

Controls.Control {
    id: row

    required property var modelData
    required property bool busy
    readonly property var reason: row.modelData.reason

    signal optionRequested
    signal logRequested

    width: ListView.view ? ListView.view.width : implicitWidth
    padding: Kirigami.Units.largeSpacing

    background: Item {
        Kirigami.Separator {
            anchors {
                left: parent.left
                right: parent.right
                bottom: parent.bottom
            }
        }
    }
    contentItem: ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Controls.Label {
                objectName: "buildName"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                elide: Text.ElideRight
                text: (row.modelData.name + " " + row.modelData.version).trim()
                font.bold: true
            }

            Controls.Label {
                objectName: "buildTime"
                textFormat: Text.PlainText
                text: row.modelData.seconds === null ? qsTr("time unknown") : Helpers.duration(row.modelData.seconds)
            }
        }

        Controls.Label {
            objectName: "buildCause"
            Layout.fillWidth: true
            visible: row.modelData.cause.length > 0
            wrapMode: Text.Wrap
            text: row.modelData.cause === "overlay" ? qsTr("An overlay of your configuration changes it, or something it is built from.") : qsTr("Its license is unfree, and the public cache of NixOS has no unfree packages.")
        }

        Controls.Label {
            objectName: "buildReason"
            Layout.fillWidth: true
            visible: row.reason !== null
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: row.reason ? Origins.text(row.reason) : ""
        }

        Controls.Label {
            objectName: "buildChain"
            Layout.fillWidth: true
            visible: row.reason !== null
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            opacity: 0.8
            text: row.reason ? row.reason.chain.slice(1).join(" › ") : ""

            font {
                family: Kirigami.Theme.fixedWidthFont.family
                pointSize: Kirigami.Theme.smallFont.pointSize
            }
        }

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            LabelButton {
                objectName: "buildOption"
                visible: row.reason !== null && row.reason.option.length > 0
                text: row.reason ? qsTr("Show %1").arg(row.reason.option) : ""
                icon.name: "view-list-details"

                onClicked: row.optionRequested()
            }

            LabelButton {
                objectName: "buildLog"
                visible: row.modelData.has_log
                enabled: !row.busy
                text: qsTr("Build Log")
                icon.name: "text-x-log"

                onClicked: row.logRequested()
            }
        }
    }
}
