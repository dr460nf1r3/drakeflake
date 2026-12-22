pragma ComponentBehavior: Bound

import QtQuick

// Keeps the pull request list in step with the flake. The model decides whether a check is due.
Item {
    id: refresh

    required property var pulls
    required property var system
    readonly property string target: [refresh.system.flake, refresh.system.host, refresh.system.target_ready, refresh.system.lock_updated, refresh.system.last_result].join("\n")

    visible: false

    onTargetChanged: {
        if (refresh.pulls && refresh.system.target_ready)
            refresh.pulls.load();
    }

    Timer {
        interval: 60000
        repeat: true
        running: refresh.pulls !== null
        triggeredOnStart: true

        onTriggered: refresh.pulls.check_if_due()
    }
}
