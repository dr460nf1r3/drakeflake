import QtQuick
import QtTest

import "../src/qml/components"

Item {
    id: root

    width: 400
    height: 300

    QtObject {
        id: store

        property string level: "info"
    }

    Component {
        id: boxComponent

        ValueComboBox {
            model: [
                {
                    value: "error",
                    text: "Errors"
                },
                {
                    value: "info",
                    text: "Normal"
                },
                {
                    value: "debug",
                    text: "Debug"
                }
            ]
            value: store.level
        }
    }

    SignalSpy {
        id: chosenSpy

        signalName: "chosen"
    }

    TestCase {
        function init(): void {
            store.level = "info";
            chosenSpy.clear();
        }

        function test_startsOnTheValue(): void {
            const box = createTemporaryObject(boxComponent, root);
            compare(box.currentValue, "info");
        }

        function test_followsAValueSetElsewhere(): void {
            const box = createTemporaryObject(boxComponent, root);
            store.level = "debug";
            compare(box.currentValue, "debug");
        }

        function test_activationReportsTheChoice(): void {
            const box = createTemporaryObject(boxComponent, root);
            chosenSpy.target = box;
            box.currentIndex = 0;
            box.activated(0);
            compare(chosenSpy.count, 1);
            compare(chosenSpy.signalArguments[0][0], "error");
        }

        function test_newModelKeepsTheValue(): void {
            const box = createTemporaryObject(boxComponent, root);
            box.model = [
                {
                    value: "debug",
                    text: "Debug"
                },
                {
                    value: "info",
                    text: "Normal"
                }
            ];
            tryCompare(box, "currentValue", "info");
        }

        name: "ValueComboBoxTests"
        when: windowShown
    }
}
