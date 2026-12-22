import QtQuick
import QtTest

import "../src/qml/main"

Item {
    id: root

    width: 400
    height: 300

    QtObject {
        id: fakeApp

        property bool programOutdated: false
        property real minimumWidth: 400
        property real minimumHeight: 300
        property real x: 10
        property real y: 20
        property real width: 800
        property real height: 600
        property int visibility: Window.Windowed
        property QtObject settingsModel: QtObject {
            property var window_geometry: ({})

            function save_window_geometry(x: real, y: real, width: real, height: real): void {
            }
        }
    }

    Component {
        id: stateComponent

        WindowState {
            app: fakeApp
            availableWidth: 1920
            availableHeight: 1080
        }
    }

    TestCase {
        function init(): void {
            fakeApp.programOutdated = false;
            fakeApp.x = 10;
            fakeApp.y = 20;
            fakeApp.width = 800;
            fakeApp.height = 600;
        }

        function restored(geometry: var): void {
            fakeApp.settingsModel.window_geometry = geometry;
            createTemporaryObject(stateComponent, root);
        }

        function test_validGeometryIsRestored(): void {
            restored({
                x: 100,
                y: 50,
                width: 1000,
                height: 700
            });
            compare([fakeApp.x, fakeApp.y, fakeApp.width, fakeApp.height], [100, 50, 1000, 700]);
        }

        function test_tooSmallIsIgnored(): void {
            restored({
                x: 100,
                y: 50,
                width: 200,
                height: 700
            });
            compare([fakeApp.x, fakeApp.y, fakeApp.width, fakeApp.height], [10, 20, 800, 600]);
        }

        function test_largerThanTheScreenIsIgnored(): void {
            restored({
                x: 0,
                y: 0,
                width: 3000,
                height: 700
            });
            compare([fakeApp.x, fakeApp.y, fakeApp.width, fakeApp.height], [10, 20, 800, 600]);
        }

        function test_negativePositionKeepsOnlyTheSize(): void {
            restored({
                x: -5,
                y: 50,
                width: 1000,
                height: 700
            });
            compare([fakeApp.x, fakeApp.y, fakeApp.width, fakeApp.height], [10, 20, 1000, 700]);
        }

        function test_positionOffTheScreenKeepsOnlyTheSize(): void {
            restored({
                x: 1800,
                y: 50,
                width: 1000,
                height: 700
            });
            compare([fakeApp.x, fakeApp.y, fakeApp.width, fakeApp.height], [10, 20, 1000, 700]);
        }

        function test_missingPositionKeepsOnlyTheSize(): void {
            restored({
                width: 1000,
                height: 700
            });
            compare([fakeApp.x, fakeApp.y, fakeApp.width, fakeApp.height], [10, 20, 1000, 700]);
        }

        function test_nothingSavedChangesNothing(): void {
            restored({});
            compare([fakeApp.x, fakeApp.y, fakeApp.width, fakeApp.height], [10, 20, 800, 600]);
        }

        function test_outdatedProgramChangesNothing(): void {
            fakeApp.programOutdated = true;
            restored({
                x: 100,
                y: 50,
                width: 1000,
                height: 700
            });
            compare([fakeApp.x, fakeApp.y, fakeApp.width, fakeApp.height], [10, 20, 800, 600]);
        }

        name: "WindowState"
    }
}
