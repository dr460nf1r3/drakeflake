import QtQuick
import QtQuick.Controls as Controls
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/pages/generations"

Item {
    id: root

    function applicationWindow(): var {
        return {
            overlay: root.Controls.Overlay.overlay
        };
    }

    width: 800
    height: 600

    Component {
        id: sheetComponent

        SwitchSheet {
        }
    }

    SignalSpy {
        id: chosenSpy

        signalName: "chosen"
    }

    TestCase {
        function test_onlyTheSwitchButtonSwitches(): void {
            const sheet = createTemporaryObject(sheetComponent, root);
            chosenSpy.target = sheet;
            chosenSpy.clear();
            sheet.show({
                id: 41,
                date: 1766480000,
                version: "26.05",
                kernel: "6.18.2"
            }, "switch");
            tryCompare(sheet, "opened", true);
            compare(findChild(sheet.contentItem, "switchKernel").text, "6.18.2");
            keyClick(Qt.Key_Return);
            compare(chosenSpy.count, 0);
            verify(sheet.opened);

            sheet.customFooterActions[0].trigger();
            compare(chosenSpy.count, 1);
            compare(chosenSpy.signalArguments[0][0], 41);
            compare(chosenSpy.signalArguments[0][1], "switch");
            tryCompare(sheet, "visible", false);
        }

        function test_asksAboutTheChosenAction_data(): var {
            return [
                {
                    tag: "test",
                    title: "Test Generation 41?",
                    button: "Test"
                },
                {
                    tag: "boot",
                    title: "Boot Generation 41?",
                    button: "Make Default"
                }
            ];
        }

        function test_asksAboutTheChosenAction(data: var): void {
            const sheet = createTemporaryObject(sheetComponent, root);
            chosenSpy.target = sheet;
            chosenSpy.clear();
            sheet.show({
                id: 41
            }, data.tag);
            compare(sheet.title, data.title);
            compare(sheet.customFooterActions[0].text, data.button);

            sheet.customFooterActions[0].trigger();
            compare(chosenSpy.signalArguments[0][1], data.tag);
        }

        function test_leavingSwitchesNothing_data(): var {
            return [
                {
                    tag: "Cancel",
                    leave: sheet => mouseClick(sheet.standardButton(Kirigami.Dialog.Cancel))
                },
                {
                    tag: "Escape",
                    leave: () => keyClick(Qt.Key_Escape)
                }
            ];
        }

        function test_leavingSwitchesNothing(data: var): void {
            const sheet = createTemporaryObject(sheetComponent, root);
            chosenSpy.target = sheet;
            chosenSpy.clear();
            sheet.show({
                id: 41
            }, "switch");
            tryCompare(sheet, "opened", true);
            data.leave(sheet);
            tryCompare(sheet, "visible", false);
            compare(chosenSpy.count, 0);
        }

        name: "SwitchSheet"
        when: windowShown
    }
}
