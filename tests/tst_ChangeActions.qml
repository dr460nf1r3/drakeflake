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

        function test_onlyASavedSettingMoves(): void {
            const actions = createTemporaryObject(actionsComponent, root, {
                stagedState: "managed"
            });
            const move = findChild(actions, "moveToMyFiles");
            verify(!move.visible);
            actions.movable = true;
            verify(move.visible);
            actions.stagedState = "set";
            verify(!move.visible);
        }

        function test_aSettingOfDrakeFlakeIsNotWrittenElsewhere(): void {
            const actions = createTemporaryObject(actionsComponent, root, {
                dirty: true,
                movable: true,
                stagedState: ""
            });
            const write = findChild(actions, "writeToMyFile");
            const hint = findChild(actions, "writeHint");
            verify(write.visible && write.enabled && !hint.visible);

            actions.writeRefusal = "It has a <b>staged</b> change.";
            verify(!write.enabled);
            verify(hint.visible);
            compare(hint.text, "It has a <b>staged</b> change.");
            compare(hint.textFormat, Text.PlainText);

            actions.writeRefusal = "";
            actions.validation = "no";
            verify(!write.enabled);
            actions.movable = false;
            verify(!write.visible);
        }

        function test_theButtonsStayWhereTheyAre(): void {
            const actions = createTemporaryObject(actionsComponent, root, {
                stagedState: "set",
                expressionMode: false
            });
            const stage = findChild(actions, "stageChange");
            waitForRendering(actions);
            const [x, width] = [stage.x, stage.width];

            actions.dirty = true;
            waitForRendering(actions);
            compare([stage.x, stage.width], [x, width]);
            actions.stagedState = "";
            waitForRendering(actions);
            compare([stage.x, stage.width], [x, width]);
        }

        name: "ChangeActions"
        when: windowShown
    }
}
