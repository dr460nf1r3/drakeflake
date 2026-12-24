pragma ComponentBehavior: Bound

import QtQuick

Item {
    id: refresh

    required property var app
    readonly property string flake: refresh.app.systemModel.flake
    readonly property string files: [refresh.app.systemModel.target_ready, refresh.app.systemModel.last_result].join("\n")

    function loadGit(): void {
        if (!refresh.app.programOutdated)
            refresh.app.generationsModel.load_git();
    }

    visible: false

    onFlakeChanged: {
        if (!refresh.app.programOutdated)
            refresh.app.generationsModel.dismiss_git_problem();
        refresh.loadGit();
    }
    onFilesChanged: refresh.loadGit()

    FleetRefresh {
        fleet: refresh.app.programOutdated ? null : refresh.app.fleetModel
        pageOpen: refresh.app.section === "fleet"
    }

    PullsRefresh {
        pulls: refresh.app.programOutdated ? null : refresh.app.pullsModel
        system: refresh.app.systemModel
    }
}
