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
    readonly property var installed: page.app.installedModel
    property string error: ""

    title: qsTr("Installed by Hand")

    actions: [
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]

    Component.onCompleted: page.installed.load_by_hand()

    ListView {
        id: list

        objectName: "byHandList"
        model: page.installed.by_hand
        currentIndex: -1

        header: ColumnLayout {
            width: ListView.view ? ListView.view.width : 0
            spacing: 0

            Controls.Label {
                objectName: "byHandIntro"
                Layout.fillWidth: true
                visible: list.count > 0
                padding: Kirigami.Units.largeSpacing
                wrapMode: Text.Wrap
                opacity: 0.75
                text: qsTr("These packages are in your user profile (nix profile or nix-env). An update of the configuration does not update them. Add a package to the configuration and apply, then remove the copy in the profile.")
            }

            Kirigami.InlineMessage {
                objectName: "byHandError"
                Layout.fillWidth: true
                Layout.margins: Kirigami.Units.smallSpacing
                visible: page.error.length > 0
                type: Kirigami.MessageType.Error
                text: Helpers.richText(page.error)
            }
        }
        delegate: ByHandRow {
            changes: page.app.changeModel
            packages: page.app.packageModel
            busy: page.app.systemModel.running

            onAddRequested: page.error = page.app.changeModel.stage_package(modelData.attr, true)
            onRemoveRequested: page.error = page.installed.remove_by_hand(modelData.element)
            onDetailsRequested: page.app.showPackage(modelData.attr)
        }

        LoadingMessage {
            objectName: "byHandPlaceholder"
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count === 0
            icon.name: "package"
            text: qsTr("Nothing is installed by hand")
        }
    }
}
