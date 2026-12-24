pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

Kirigami.ScrollablePage {
    id: page

    required property var app
    required property bool busy

    signal updateRequested

    title: qsTr("Update Preview")

    actions: [
        Kirigami.Action {
            objectName: "previewUpdate"
            text: qsTr("Update All")
            icon.name: "system-upgrade"
            visible: result.moved.length > 0
            enabled: !page.busy
            tooltip: qsTr("Update every input to its newest revision (nix flake update)")

            onTriggered: page.updateRequested()
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]

    PreviewResult {
        id: result

        app: page.app
    }
}
