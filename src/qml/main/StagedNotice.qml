pragma ComponentBehavior: Bound

import QtQuick

// Every page stages the same way, so the way to the Changes page is offered here once.
Item {
    id: notice

    required property var app
    readonly property int count: notice.app.changeModel.count
    property int seen: 0

    onCountChanged: {
        const more = notice.count > notice.seen;
        notice.seen = notice.count;

        if (!more || shown.running || notice.app.section === "changes" || notice.app.tour.active)
            return;

        shown.start();
        notice.app.showPassiveNotification(qsTr("Staged. It takes effect after you apply the changes."), shown.interval, qsTr("Show Changes"), () => notice.app.showSection("changes"));
    }

    Connections {
        function onSectionChanged(): void {
            if (!shown.running || notice.app.section !== "changes")
                return;

            shown.stop();
            notice.app.hidePassiveNotification();
        }

        target: notice.app
    }

    // Several packages added in a row share one notice.
    Timer {
        id: shown

        interval: 7000
    }
}
