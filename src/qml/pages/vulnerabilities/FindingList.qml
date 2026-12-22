pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "severity.js" as Severity

ColumnLayout {
    id: details

    required property var findings

    signal linkRequested(string cve)
    signal hideRequested(string cve, bool hide)
    signal reasonsRequested

    spacing: Kirigami.Units.largeSpacing

    Repeater {
        model: details.findings

        delegate: ColumnLayout {
            id: finding

            required property var modelData

            Layout.fillWidth: true
            spacing: 0
            opacity: finding.modelData.hidden ? 0.6 : 1

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.largeSpacing

                Controls.Label {
                    objectName: "findingId"
                    textFormat: Text.PlainText
                    text: finding.modelData.cve
                    font.bold: true
                }

                Tag {
                    text: Severity.text(finding.modelData.score)
                    tone: Severity.tone(finding.modelData.score)
                }

                IconButton {
                    objectName: "findingLink"
                    text: qsTr("Open %1 on nvd.nist.gov").arg(finding.modelData.cve)
                    icon.name: "internet-services"

                    onClicked: details.linkRequested(finding.modelData.cve)
                }

                IconButton {
                    objectName: "findingHide"
                    text: finding.modelData.hidden ? qsTr("Show it again") : qsTr("Hide it for this package, in every version")
                    icon.name: finding.modelData.hidden ? "view-visible" : "view-hidden"

                    onClicked: details.hideRequested(finding.modelData.cve, !finding.modelData.hidden)
                }

                Item {
                    Layout.fillWidth: true
                }
            }

            Controls.Label {
                Layout.fillWidth: true
                visible: text.length > 0
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                text: finding.modelData.description
                opacity: 0.8
            }
        }
    }

    LabelButton {
        objectName: "vulnerableReasons"
        text: qsTr("Why is it here?")
        icon.name: "drive-harddisk"

        onClicked: details.reasonsRequested()
    }
}
