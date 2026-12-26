import QtQuick
import QtTest

import "../src/qml/components"

Item {
    id: root

    width: 400
    height: 300

    Component {
        id: checkBox

        CheckBox {
            text: "Box"
        }
    }

    Component {
        id: radioButton

        RadioButton {
            text: "Radio"
        }
    }

    Component {
        id: toggle

        Switch {
            text: "Switch"
        }
    }

    TestCase {
        id: testCase

        // The part of the control that holds its frame while it is off.
        function frameOf(control: Item): var {
            return control.indicator.border ?? control.indicator.children[0].border;
        }

        function test_theFrameOfAnEmptyBoxStandsOut_data(): var {
            return [
                {
                    tag: "check box",
                    component: checkBox
                },
                {
                    tag: "radio button",
                    component: radioButton
                },
                {
                    tag: "switch",
                    component: toggle
                }
            ];
        }

        function test_theFrameOfAnEmptyBoxStandsOut(data: var): void {
            const control = createTemporaryObject(data.component, root);
            const fill = control.indicator.color ?? control.indicator.children[0].color;
            const frame = testCase.frameOf(control).color;
            verify(Math.abs(frame.hslLightness - fill.hslLightness) > 0.3, "the frame " + frame + " on " + fill);
        }

        function test_aCheckedBoxHasTheFrameOfTheStyle(): void {
            const control = createTemporaryObject(checkBox, root);
            const empty = testCase.frameOf(control).color.toString();
            control.checked = true;
            tryVerify(() => testCase.frameOf(control).color.toString() !== empty);
        }

        name: "Indicators"
        when: windowShown
    }
}
