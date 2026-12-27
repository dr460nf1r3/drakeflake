pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import QtTest

import "../src/qml/components"

Item {
    id: root

    width: 600
    height: 400

    GridLayout {
        columns: 2

        FieldLabel {
            text: "Text:"
        }

        Controls.TextField {
        }

        FieldLabel {
            text: "Choice:"
        }

        FilterPicker {
            options: [
                {
                    value: "",
                    label: "None"
                }
            ]
        }

        FieldLabel {
            text: "Boxes:"
        }

        Flow {
            Layout.fillWidth: true

            CheckBox {
                text: "One"
            }

            CheckBox {
                text: "Two"
            }
        }

        FieldLabel {
            text: "Lines:"
        }

        Controls.TextArea {
            text: "one\ntwo"
        }

        FieldLabel {
            text: "Many lines:"
        }

        MultiLineField {
            text: "one\ntwo"
        }

        FieldLabel {
            text: "Shown:"
        }

        Controls.Label {
            text: "plain"
        }

        FieldLabel {
            text: "Second:"
        }

        Flow {
            Layout.fillWidth: true

            Controls.TextField {
                id: first
            }

            Controls.Label {
                text: "the first one is hidden"
            }
        }
    }

    TestCase {
        function test_theLabelStandsOnTheFirstLineOfItsField(): void {
            first.visible = false;
            waitForPolish(root.Window.window);
            const items = Array.from(root.children[0].children);

            for (let i = 0; i < items.length; i += 2) {
                const label = items[i];
                const field = items[i + 1] instanceof Flow ? items[i + 1].children[i === 12 ? 1 : 0] : items[i + 1];
                fuzzyCompare(label.mapToItem(root, 0, label.baselineOffset).y, field.mapToItem(root, 0, field.baselineOffset).y, 1, label.text);
            }
        }

        function test_aBoxStartsAtTheEdge(): void {
            compare(root.children[0].children[5].children[0].indicator.x, 0);
        }

        name: "FieldLabel"
        when: windowShown
    }
}
