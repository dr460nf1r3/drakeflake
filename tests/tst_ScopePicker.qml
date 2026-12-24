import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/components"

Item {
    id: root

    function applicationWindow(): var {
        return {
            overlay: root.Controls.Overlay.overlay
        };
    }

    width: 800
    height: 600

    FakeSpecialisations {
        id: fakeChanges
    }

    Component {
        id: pickerComponent

        ScopePicker {
            changes: fakeChanges
            specialisation: ""
            general: [
                {
                    value: "",
                    label: "All"
                }
            ]
            generalValue: ""
        }
    }

    SignalSpy {
        id: namedSpy

        signalName: "specialisationPicked"
    }

    SignalSpy {
        id: generalSpy

        signalName: "generalPicked"
    }

    TestCase {
        function opened(): var {
            const picker = createTemporaryObject(pickerComponent, root);
            namedSpy.target = picker;
            generalSpy.target = picker;
            namedSpy.clear();
            generalSpy.clear();
            return picker;
        }

        function test_itOffersTheKnownNamesAndTheChosenNewOne(): void {
            const picker = opened();
            compare(picker.options.map(option => option.value), ["", "specialisation:gaming", "new:"]);
            picker.specialisation = "travel";
            compare(picker.options.map(option => option.value), ["", "specialisation:gaming", "specialisation:travel", "new:"]);
            verify(picker.displayText.includes("travel"), picker.displayText);
            picker.specialisationsAllowed = false;
            picker.specialisation = "";
            compare(picker.options.length, 1);
        }

        function test_aPickNamesTheScope(): void {
            const picker = opened();
            picker.choose("specialisation:gaming");
            compare(namedSpy.signalArguments[0][0], "gaming");
            picker.specialisation = "gaming";
            picker.choose("");
            compare(generalSpy.signalArguments[0][0], "");
        }

        function test_onlyACheckedNameIsTaken(): void {
            const picker = opened();
            picker.choose("new:");
            tryCompare(picker.dialog, "opened", true);
            const field = findChild(picker.dialog.contentItem, "specialisationField");
            const confirm = picker.dialog.customFooterActions[0];
            verify(!confirm.enabled);

            field.text = "1 bad";
            verify(!confirm.enabled);
            verify(findChild(picker.dialog.contentItem, "specialisationProblem").text.includes("&lt;b&gt;"));
            picker.dialog.submit();
            compare(namedSpy.count, 0);

            field.text = " on-battery ";
            confirm.trigger();
            compare(namedSpy.signalArguments[0][0], "on-battery");
            tryCompare(picker.dialog, "visible", false);
        }

        name: "ScopePicker"
        when: windowShown
    }
}
