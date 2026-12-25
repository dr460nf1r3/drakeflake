import QtQuick
import QtTest

import "../src/qml/main"

Item {
    id: root

    FakeApp {
        id: fakeApp

        section: "overview"

        systemModel: FakeModel {
            property string flake: "/alpha"
            property string host: "alpha"
            property string last_result: ""
            property bool lock_updated: false
            property bool target_ready: true

            of: "SystemModel"
        }
        generationsModel: FakeModel {
            id: fakeGenerations

            property int loads: 0
            property int dismissed: 0

            function load_git(): void {
                fakeGenerations.loads += 1;
            }

            function dismiss_git_problem(): void {
                fakeGenerations.dismissed += 1;
            }

            of: "GenerationsModel"
            helpers: ["loads", "dismissed"]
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
