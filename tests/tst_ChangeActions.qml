import QtQuick
import QtTest

import "../src/qml/pages/optiondetails"

Item {
    id: root

    width: 600
    height: 400

    Component {
        id: actionsComponent

        ChangeActions {
            width: root.width
            editable: true
            expressionMode: true
            kind: "string"
            validation: ""
            stageError: ""
            dirty: false
            stagedState: "set"
            checkStatus: "failed"
            checkMessage: "error: undefined variable <b>\nat /etc/nixos/alpha.nix:3:5\n  3| foo"
        }
    }

    TestCase {
        function test_everyLineOfAnErrorIsShown(): void {
            const actions = createTemporaryObject(actionsComponent, root);
            const text = findChild(actions, "checkMessage").text;
            verify(text.includes("undefined variable &lt;b&gt;"), text);
            verify(text.includes("alpha.nix:3:5<br>  3| foo"), text);
        }

        name: "ChangeActions"
        when: windowShown
    }
}
