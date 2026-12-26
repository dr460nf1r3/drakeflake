pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

// The banner that the machine started an older generation.
Kirigami.InlineMessage {
    id: banner

    required property var app
    required property Item owner
    // Goes away once the user was asked. The other one stays until the older generation is the default or no longer runs.
    property bool asks: false
    readonly property var rescue: banner.app.rescueModel
    readonly property var found: banner.rescue?.state ?? null
    readonly property PageLoad content: PageLoad {
        owner: banner.owner
        targetReady: banner.app.systemModel.target_ready
        running: banner.app.systemModel.running

        onLoad: banner.rescue?.load()
    }
    readonly property Component details: Component {
        RescuePage {
            app: banner.app
        }
    }

    objectName: "rescueMessage"
    visible: banner.found !== null && banner.rescue.active && !(banner.asks && banner.found.asked)
    type: Kirigami.MessageType.Warning
    text: banner.found ? qsTr("This machine started generation %1, the default is %2.").arg(banner.found.generation).arg(banner.found.default_generation) : ""

    actions: [
        Kirigami.Action {
            objectName: "rescueShow"
            text: qsTr("Show What Differs")
            icon.name: "vcs-diff"

            onTriggered: Helpers.showDetails(banner.app, "generations", "isRescue", banner.details, {})
        },
        Kirigami.Action {
            objectName: "rescueNotNow"
            text: qsTr("Not Now")
            icon.name: "dialog-close"
            visible: banner.asks

            onTriggered: banner.rescue.not_now()
        }
    ]
}
