pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../checkup"

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var checkup: page.app.checkupModel
    readonly property var own: page.checkup.own_files
    readonly property var plan: page.own.plan
    readonly property bool written: page.own.outcome.state.length > 0

    title: qsTr("Review File Changes")

    actions: [
        Kirigami.Action {
            objectName: "writeOwn"
            text: page.plan.length === 1 ? qsTr("Change 1 File") : qsTr("Change %1 Files").arg(page.plan.length)
            icon.name: "document-save"
            visible: page.plan.length > 0
            enabled: !page.app.systemModel.running

            onTriggered: page.checkup.apply_own()
        },
        Kirigami.Action {
            objectName: "closeOwn"
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: {
                page.checkup.drop_own();

                if (outcome.settled)
                    page.checkup.dismiss_own();

                page.app.pageStack.removePage(page);
            }
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        OutcomeMessage {
            id: outcome

            app: page.app
        }

        LoadingMessage {
            objectName: "ownPlaceholder"
            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.gridUnit * 4
            visible: page.plan.length === 0 && !page.written
            busy: page.own.planning
            icon.name: page.own.planning ? "" : "data-error"
            text: page.own.planning ? qsTr("Preparing the changes…") : qsTr("Nothing can be changed")
            explanation: page.own.planning ? "" : Helpers.richText(page.own.error)
        }

        ErrorMessage {
            Layout.fillWidth: true
            problem: page.plan.length > 0 ? page.own.error : ""
        }

        Repeater {
            model: page.own.notes

            delegate: Kirigami.InlineMessage {
                required property string modelData

                objectName: "ownNote"
                Layout.fillWidth: true
                visible: true
                type: Kirigami.MessageType.Warning
                text: Helpers.richText(modelData)
            }
        }

        Controls.Label {
            objectName: "ownCommitNote"
            Layout.fillWidth: true
            visible: page.plan.length > 0
            wrapMode: Text.Wrap
            text: page.own.moves ? qsTr("Either all of these files change, or none. An automatic commit holds all of them.") : qsTr("The changes are not committed.")
        }

        FileChanges {
            Layout.fillWidth: true
            app: page.app
            plan: page.plan
        }
    }
}
