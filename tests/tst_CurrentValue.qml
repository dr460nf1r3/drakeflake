import QtQuick
import QtQuick.Window
import QtTest

import "../src/qml/pages/optiondetails"

Item {
    id: root

    width: 600
    height: 400

    FakeApp {
        id: fakeApp
    }

    Component {
        id: sectionComponent

        CurrentValueSection {
            app: fakeApp
            info: ({})
            width: root.width
        }
    }

    TestCase {
        function info(state: string, text: string): var {
            return {
                name: "services.a.enable",
                type: "boolean",
                valueState: state,
                valueDisplay: text
            };
        }

        function test_nothingMovesWhenTheValueArrives(): void {
            const section = createTemporaryObject(sectionComponent, root, {
                info: info("loading", "")
            });
            waitForPolish(section.Window.window);
            const before = section.implicitHeight;
            section.info = info("ready", "true");
            waitForPolish(section.Window.window);
            compare(section.implicitHeight, before);
        }

        name: "CurrentValue"
        when: windowShown
    }
}
