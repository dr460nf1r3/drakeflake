import QtQuick
import QtTest

import "../src/qml/pages/actions"

Item {
    id: root

    width: 700
    height: 500

    FakePins {
        id: fakePins
    }

    Component {
        id: tipsComponent

        HardwareTips {
            width: root.width
            pins: fakePins
            severalSystems: false
        }
    }

    SignalSpy {
        id: stageSpy

        signalName: "stageRequested"
    }

    TestCase {
        function init(): void {
            fakePins.reset();
            fakePins.hardware = {
                name: "LENOVO ThinkPad T480",
                cpu: "intel",
                wantsModule: true
            };
        }

        function test_hiddenWithoutHardwareOrNeed(): void {
            const tips = createTemporaryObject(tipsComponent, root);
            verify(tips.visible);
            fakePins.hardware = {
                name: "x",
                cpu: "intel",
                wantsModule: false
            };
            verify(!tips.visible);
            fakePins.hardware = null;
            verify(!tips.visible);
        }

        function test_theUserPicksAModule(): void {
            const tips = createTemporaryObject(tipsComponent, root);
            const result = findChild(tips, "hardwareResult");
            stageSpy.target = tips;
            stageSpy.clear();
            verify(!result.visible);

            fakePins.modules = [];
            compare(result.text, "No module is made for this model.");

            fakePins.modules = ["lenovo-thinkpad-t480"];
            tips.severalSystems = true;
            verify(result.text.includes("every system"));
            tryVerify(() => findChild(tips, "stageModule") !== null);
            findChild(tips, "stageModule").clicked();
            compare(stageSpy.signalArguments[0][0], "lenovo-thinkpad-t480");
        }

        name: "HardwareTips"
        when: windowShown
    }
}
