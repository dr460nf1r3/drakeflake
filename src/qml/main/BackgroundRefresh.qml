pragma ComponentBehavior: Bound

import QtQuick

Item {
    id: refresh

    required property var app

    visible: false

    FleetRefresh {
        fleet: refresh.app.programOutdated ? null : refresh.app.fleetModel
        pageOpen: refresh.app.section === "fleet"
    }

    PullsRefresh {
        pulls: refresh.app.programOutdated ? null : refresh.app.pullsModel
        system: refresh.app.systemModel
    }
}
