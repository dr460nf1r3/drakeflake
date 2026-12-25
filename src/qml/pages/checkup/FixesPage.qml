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
    // Whether the settings to remove are tried out first.
    property bool proves: false
    readonly property var checkup: page.app.checkupModel
    readonly property var plan: page.checkup.plan

    title: qsTr("Review Fixes")

    actions: [
        Kirigami.Action {
            objectName: "applyFixes"
            text: page.plan.length === 1 ? qsTr("Change 1 File") : qsTr("Change %1 Files").arg(page.plan.length)
            icon.name: "document-save"
            visible: page.plan.length > 0
            enabled: !page.app.systemModel.running

            onTriggered: {
                page.checkup.apply_plan();
                page.app.pageStack.removePage(page);
            }
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: {
                page.checkup.drop_plan();
                page.app.pageStack.removePage(page);
            }
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        LoadingMessage {
            objectName: "fixesPlaceholder"
            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.gridUnit * 4
            visible: page.plan.length === 0
            busy: page.checkup.planning
            icon.name: page.checkup.planning ? "" : "data-error"
            text: page.checkup.planning ? qsTr("Preparing the changes…") : qsTr("Nothing can be changed")
            explanation: {
                if (page.checkup.planning)
                    return page.proves ? qsTr("Every host that uses the files is evaluated with and without the settings.") : "";

                return Helpers.richLines(page.checkup.error.split("\n"));
            }
        }

        Kirigami.InlineMessage {
            objectName: "fixesNotes"
            Layout.fillWidth: true
            visible: page.plan.length > 0 && page.checkup.useless.notes.length > 0
            type: Kirigami.MessageType.Information
            text: Helpers.richLines(page.checkup.useless.notes)
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.plan.length > 0
            wrapMode: Text.Wrap
            text: qsTr("The changes are not committed. When flake.nix changes, Nix brings flake.lock in line with it.")
        }

        FileChanges {
            Layout.fillWidth: true
            app: page.app
            plan: page.plan
        }
    }
}
