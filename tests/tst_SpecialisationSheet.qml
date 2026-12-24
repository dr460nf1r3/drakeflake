import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages/generations"

Item {
    id: root

    readonly property var generation: ({
            id: 41,
            running: true,
            running_specialisation: "gaming",
            specialisations: ["gaming", "on-battery"]
        })

    function applicationWindow(): var {
        return {
            overlay: root.Controls.Overlay.overlay
        };
    }

    width: 800
    height: 600

    Component {
        id: sheetComponent

        SpecialisationSheet {
        }
    }

    SignalSpy {
        id: confirmedSpy

        signalName: "confirmed"
    }

    TestCase {
        function opened(name: string): var {
            const sheet = createTemporaryObject(sheetComponent, root);
            confirmedSpy.target = sheet;
            confirmedSpy.clear();
            sheet.show(root.generation, name);
            tryCompare(sheet, "opened", true);
            return sheet;
        }

        function test_theRunningOneIsMarkedAndNotSwitchedTo(): void {
            const sheet = opened("gaming");
            const box = findChild(sheet.contentItem, "specialisationBox");
            compare(box.options.map(option => option.label), ["Normal", "gaming (running)", "on-battery"]);
            verify(!sheet.customFooterActions[0].enabled);
        }

        function test_onlyTheSwitchButtonSwitches(): void {
            const sheet = opened("on-battery");
            keyClick(Qt.Key_Return);
            compare(confirmedSpy.count, 0);
            sheet.customFooterActions[0].trigger();
            compare(confirmedSpy.signalArguments[0][0], 41);
            compare(confirmedSpy.signalArguments[0][1], "specialisation:on-battery");
            tryCompare(sheet, "visible", false);
        }

        function test_normalTestsTheGenerationItself(): void {
            const sheet = opened("");
            sheet.customFooterActions[0].trigger();
            compare(confirmedSpy.signalArguments[0][1], "test");
        }

        function test_aRunWaits(): void {
            const sheet = opened("on-battery");
            sheet.busy = true;
            verify(!sheet.customFooterActions[0].enabled);
        }

        name: "SpecialisationSheet"
        when: windowShown
    }
}
