pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

SearchHeader {
    id: bar

    required property int drafts
    required property bool canStage
    required property bool exists
    // The options that still need a value.
    required property var missing
    required property list<string> problems

    signal stageRequested
    signal discardRequested

    ErrorMessage {
        objectName: "entryProblem"
        Layout.fillWidth: true
        problems: bar.problems
    }

    Controls.Label {
        objectName: "entryMissing"
        Layout.fillWidth: true
        visible: bar.missing.length > 0
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        text: bar.missing.length === 1 ? qsTr("%1 needs a value before this entry can be staged.").arg(bar.missing[0]) : qsTr("These options need a value before this entry can be staged: %1").arg(bar.missing.join(", "))
    }

    Flow {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        LabelButton {
            objectName: "stageEntry"
            text: bar.drafts === 0 ? (bar.exists ? qsTr("Stage Changes") : qsTr("Stage Empty Entry")) : bar.drafts === 1 ? qsTr("Stage 1 Option") : qsTr("Stage %1 Options").arg(bar.drafts)
            icon.name: "dialog-ok-apply"
            highlighted: true
            enabled: bar.canStage && bar.missing.length === 0

            onClicked: bar.stageRequested()
        }

        LabelButton {
            visible: bar.missing.length > 0
            text: qsTr("Stage Anyway")
            icon.name: "dialog-ok-apply"

            onClicked: bar.stageRequested()
        }

        LabelButton {
            objectName: "discardFields"
            text: qsTr("Discard Input")
            icon.name: "document-revert"
            enabled: bar.drafts > 0

            onClicked: bar.discardRequested()
        }
    }
}
