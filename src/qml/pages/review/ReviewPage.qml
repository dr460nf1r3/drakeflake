pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Kirigami.ScrollablePage {
    id: page

    required property var app
    property var plan: []
    property bool busy: false
    property string busyText: qsTr("Preparing the changes…")
    property string busyExplanation: ""
    property bool refused: false
    property string refusal: ""
    property string problem: ""
    property var notes: []
    property int noteType: Kirigami.MessageType.Information
    property string commitNote: qsTr("This writes your own files at once, without staging or a commit. When flake.nix changes, Nix brings flake.lock in line with it.")
    // A layout keeps the height of one that has become empty.
    property bool detailed: false
    default property alias details: detailsLayout.data

    signal confirmed
    signal closed

    actions: [
        Kirigami.Action {
            objectName: "applyChanges"
            text: page.plan.length === 1 ? qsTr("Change 1 File") : qsTr("Change %1 Files").arg(page.plan.length)
            icon.name: "document-save"
            visible: page.plan.length > 0
            enabled: !page.app.systemModel.running

            onTriggered: page.confirmed()
        },
        Kirigami.Action {
            objectName: "closeReview"
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.closed()
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        LoadingMessage {
            objectName: "reviewPlaceholder"
            Layout.fillWidth: true
            Layout.maximumWidth: Kirigami.Units.gridUnit * 40
            Layout.alignment: Qt.AlignHCenter
            Layout.topMargin: Kirigami.Units.gridUnit * 4
            visible: page.busy || page.refused
            busy: page.busy
            icon.name: page.busy ? "" : "data-error"
            text: page.busy ? page.busyText : qsTr("Nothing can be changed")
            explanation: page.busy ? page.busyExplanation : Helpers.richLines(page.refusal.split("\n"))
        }

        ErrorMessage {
            objectName: "reviewProblem"
            Layout.fillWidth: true
            problem: page.problem
        }

        ColumnLayout {
            id: detailsLayout

            Layout.fillWidth: true
            visible: page.detailed
            spacing: Kirigami.Units.largeSpacing
        }

        InlineMessage {
            objectName: "reviewNotes"
            Layout.fillWidth: true
            visible: page.plan.length > 0 && page.notes.length > 0
            type: page.noteType
            text: Helpers.richLines(page.notes)
        }

        Controls.Label {
            objectName: "commitNote"
            Layout.fillWidth: true
            visible: page.plan.length > 0
            wrapMode: Text.Wrap
            text: page.commitNote
        }

        FileChanges {
            Layout.fillWidth: true
            app: page.app
            plan: page.plan
        }
    }
}
