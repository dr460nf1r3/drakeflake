import QtQuick
import QtTest

import "../src/qml/pages/overview"

Item {
    id: root

    RunningLabel {
        id: label

        running: null
    }

    TestCase {
        function test_theVersionCanBeLeftOut(): void {
            label.running = {
                id: 41,
                version: "custom-26.11"
            };
            compare(label.text, "Generation 41 · custom-26.11");
            label.hideVersion = true;
            compare(label.text, "Generation 41");
            label.hideVersion = false;
        }

        function test_nothingRunsWithoutAGeneration(): void {
            label.running = null;
            compare(label.text, "");
        }

        name: "RunningLabelTests"
    }
}
