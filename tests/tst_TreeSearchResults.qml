import QtQuick
import QtTest

import "../src/qml/pages/tree"

Item {
    id: root

    width: 400
    height: 300

    Component {
        id: resultsComponent

        TreeSearchResults {
            anchors.fill: parent
            app: null
            options: null
            prefix: ""
            model: [
                {
                    name: "services.alpha.enable",
                    summary: "Whether to start <b>alpha</b>.",
                    has_entries: true
                },
                {
                    name: "services.beta.enable"
                }
            ]
        }
    }

    SignalSpy {
        id: entries

        signalName: "entriesRequested"
    }

    TestCase {
        function test_theFocusedRowIsFramed(): void {
            const results = createTemporaryObject(resultsComponent, root);
            tryVerify(() => results.itemAtIndex(1) !== null);
            const frames = [0, 1].map(index => findChild(results.itemAtIndex(index), "focusFrame"));
            results.itemAtIndex(1).forceActiveFocus(Qt.TabFocusReason);
            compare(frames.map(frame => frame.visible), [false, true]);
        }

        function test_aHitSaysWhatItIsAndLeadsToItsEntries(): void {
            const results = createTemporaryObject(resultsComponent, root);
            tryVerify(() => results.itemAtIndex(1) !== null);
            const at = (index, name) => findChild(results.itemAtIndex(index), name);
            compare(at(0, "hitSummary").text, "Whether to start <b>alpha</b>.");
            compare(at(0, "hitSummary").textFormat, Text.PlainText);
            verify(!at(1, "hitSummary").visible);
            verify(!at(1, "rowEntries").visible);

            entries.target = results;
            at(0, "rowEntries").clicked();
            compare(entries.signalArguments[0][0], "services.alpha.enable");
        }

        name: "TreeSearchResults"
        when: windowShown
    }
}
