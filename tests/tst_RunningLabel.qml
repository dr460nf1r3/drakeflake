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
                of_this_host: true,
                id: 41,
                version: "custom-26.11"
            };
            compare(label.text, "Generation 41 · custom-26.11");
            label.hideVersion = true;
            compare(label.text, "Generation 41");
            label.hideVersion = false;
        }

        function test_aSystemWithoutAGenerationHasAVersion(): void {
            label.running = {
                of_this_host: true,
                id: null,
                version: "26.11"
            };
            verify(label.visible);
            verify(label.text.endsWith(" · 26.11"), label.text);
        }

        function test_aHomeWithoutGenerationsHasNoSystemToName(): void {
            label.running = {
                of_this_host: true,
                id: null,
                version: ""
            };
            label.wholeSystem = false;
            verify(!label.visible);
            label.wholeSystem = true;
        }

        function test_anotherHostShowsNothingOfThisMachine(): void {
            label.running = {
                of_this_host: false,
                id: 41,
                version: "26.11"
            };
            verify(!label.visible);
        }

        function test_nothingRunsWithoutAGeneration(): void {
            label.running = null;
            compare(label.text, "");
        }

        name: "RunningLabelTests"
    }
}
