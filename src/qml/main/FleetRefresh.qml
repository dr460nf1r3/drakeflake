pragma ComponentBehavior: Bound

import QtQuick

// Runs the fleet status check in the background, as the status_refresh setting says.
Item {
    id: refresh

    required property var fleet
    required property bool pageOpen
    readonly property var settings: refresh.fleet ? refresh.fleet.settings : ({})
    readonly property string mode: refresh.settings.status_refresh || "off"
    readonly property int minutes: Math.max(1, refresh.settings.status_minutes || 5)
    readonly property bool ready: refresh.fleet !== null && refresh.fleet.available && !refresh.fleet.loading && refresh.fleet.problem.length === 0 && refresh.fleet.nodes.length > 0
    readonly property bool active: refresh.ready && (refresh.mode === "app" || refresh.mode === "app_tray" || (refresh.mode === "page" && refresh.pageOpen))
    readonly property bool checking: refresh.fleet !== null && refresh.fleet.checking === true
    readonly property alias interval: timer.interval

    function checkIfDue(): void {
        if (refresh.active && refresh.fleet.check_due())
            refresh.fleet.check_all();
    }

    visible: false

    // The check changes what `ready` reads, so it waits until the binding is done.
    onActiveChanged: Qt.callLater(refresh.checkIfDue)
    // A check started by hand restarts the interval too.
    onCheckingChanged: {
        if (refresh.checking && timer.running)
            timer.restart();
    }
    Component.onCompleted: refresh.checkIfDue()

    Timer {
        id: timer

        interval: refresh.minutes * 60000
        repeat: true
        running: refresh.active

        onTriggered: refresh.fleet.check_all()
    }
}
