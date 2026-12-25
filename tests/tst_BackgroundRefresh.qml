import QtQuick
import QtTest

import "../src/qml/main"

Item {
    id: root

    QtObject {
        id: fakeApp

        readonly property bool programOutdated: false
        readonly property string section: "overview"
        readonly property var fleetModel: null
        readonly property var pullsModel: null
        readonly property var systemModel: QtObject {
            property string flake: "/alpha"
            property string host: "alpha"
            property string last_result: ""
            property string lock_updated: ""
            property bool target_ready: true
        }
        readonly property var generationsModel: QtObject {
            id: fakeGenerations

            property int loads: 0
            property int dismissed: 0

            function load_git(): void {
                fakeGenerations.loads += 1;
            }

            function dismiss_git_problem(): void {
                fakeGenerations.dismissed += 1;
            }
        }
    }

    Component {
        id: refreshComponent

        BackgroundRefresh {
            app: fakeApp
        }
    }

    TestCase {
        function test_aProblemStaysWithItsFlake(): void {
            verify(createTemporaryObject(refreshComponent, root) !== null);
            const git = fakeApp.generationsModel;
            const before = git.dismissed;

            fakeApp.systemModel.host = "beta";
            fakeApp.systemModel.last_result = "done";
            compare(git.dismissed, before);
            fakeApp.systemModel.flake = "/beta";
            compare(git.dismissed, before + 1);
        }

        name: "BackgroundRefresh"
        when: windowShown
    }
}
