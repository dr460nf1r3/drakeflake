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
            scope: "system"
            homePrefix: ""
            model: [
                {
                    name: "services.alpha.enable"
                },
                {
                    name: "services.beta.enable"
                }
            ]
        }
    }

    TestCase {
        function test_theFocusedRowIsFramed(): void {
            const results = createTemporaryObject(resultsComponent, root);
            tryVerify(() => results.itemAtIndex(1) !== null);
            const frames = [0, 1].map(index => findChild(results.itemAtIndex(index), "focusFrame"));
            results.itemAtIndex(1).forceActiveFocus(Qt.TabFocusReason);
            compare(frames.map(frame => frame.visible), [false, true]);
        }

        name: "TreeSearchResults"
        when: windowShown
    }
}
