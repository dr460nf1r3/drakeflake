pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "open.js" as OwnFiles

Kirigami.ScrollablePage {
    id: page

    required property var app
    required property string option
    // Only for a typed value, which is no draft any more once it is written.
    property string draftKey: ""
    property string draft: ""
    readonly property bool writes: page.draftKey.length > 0
    readonly property var checkup: page.app.checkupModel
    readonly property var own: page.checkup.own_files
    readonly property string stage: page.own.outcome.state
    readonly property bool written: OwnFiles.isWritten(page.stage)

    title: page.writes ? qsTr("Write to My File") : qsTr("Move to My Files")

    actions: Kirigami.Action {
        text: qsTr("Close")
        icon.name: "dialog-close"
        displayHint: Kirigami.DisplayHint.IconOnly

        onTriggered: page.app.pageStack.removePage(page)
    }

    onWrittenChanged: {
        if (!page.written)
            return;

        if (page.writes && JSON.stringify(page.app.unstagedDrafts[page.draftKey]) === page.draft)
            page.app.storeDraft(page.draftKey, null);

        page.app.pageStack.removePage(page);
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Kirigami.Heading {
            Layout.fillWidth: true
            level: 2
            textFormat: Text.PlainText
            wrapMode: Text.WrapAnywhere
            text: page.option
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.own.targets.length > 0
            wrapMode: Text.Wrap
            text: page.writes ? qsTr("The value goes into the file you choose, and nothing is staged. The change is shown first.") : qsTr("The setting goes into the file you choose and leaves the generated one. The changes are shown first.")
        }

        LoadingMessage {
            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.gridUnit * 4
            visible: page.own.targets.length === 0
            busy: page.own.listing
            icon.name: page.own.listing ? "" : "data-error"
            text: page.own.listing ? qsTr("Looking for the files of this host…") : page.own.targetsError.length > 0 ? page.writes ? qsTr("The value cannot be written") : qsTr("The setting cannot be moved") : qsTr("The host imports no file of yours")
            explanation: page.own.listing ? "" : Helpers.richText(page.own.targetsError)
        }

        Repeater {
            model: page.own.targets

            delegate: ColumnLayout {
                id: target

                required property var modelData

                Layout.fillWidth: true
                spacing: 0

                LabelButton {
                    objectName: "moveTarget"
                    Layout.fillWidth: true
                    Layout.maximumWidth: Math.ceil(implicitWidth)
                    enabled: target.modelData.refusal.length === 0
                    text: target.modelData.file
                    icon.name: "document-open"

                    onClicked: {
                        page.checkup.plan_move(page.option, target.modelData.file);
                        OwnFiles.review(page.app);
                    }
                }

                Controls.Label {
                    objectName: "moveRefusal"
                    Layout.fillWidth: true
                    visible: text.length > 0
                    textFormat: Text.PlainText
                    wrapMode: Text.Wrap
                    opacity: 0.75
                    font: Kirigami.Theme.smallFont
                    text: target.modelData.refusal
                }
            }
        }
    }
}
