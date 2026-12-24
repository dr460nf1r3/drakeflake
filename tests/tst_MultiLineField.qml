import QtQuick
import QtTest

import "../src/qml/components"

Item {
    id: root

    width: 800
    height: 600

    Component {
        id: multiLineFieldComponent

        MultiLineField {
            width: 300
            height: 120
        }
    }

    Component {
        id: chainComponent

        Column {
            property alias before: before
            property alias field: chained
            property alias after: after

            TextInput {
                id: before

                width: 100
                height: 20
                activeFocusOnTab: true
            }

            MultiLineField {
                id: chained

                width: 300
                height: 120
            }

            TextInput {
                id: after

                width: 100
                height: 20
                activeFocusOnTab: true
            }
        }
    }

    SignalSpy {
        id: textEditedSpy

        signalName: "textEdited"
    }

    TestCase {
        function test_notEditingByDefault(): void {
            let field = createTemporaryObject(multiLineFieldComponent, root);
            verify(!!field, "Component exists");
            compare(field.editing, false);
        }

        function test_tapFocuses(): void {
            let field = createTemporaryObject(multiLineFieldComponent, root);
            verify(!!field, "Component exists");
            mouseClick(field);
            tryCompare(field, "editing", true);
        }

        function test_focusedAssignReports(): void {
            let field = createTemporaryObject(multiLineFieldComponent, root);
            verify(!!field, "Component exists");
            textEditedSpy.target = field;
            textEditedSpy.clear();
            mouseClick(field);
            tryCompare(field, "editing", true);
            field.text = "typed";
            tryCompare(textEditedSpy, "count", 1);
            compare(textEditedSpy.signalArguments[0][0], "typed");
        }

        function test_unfocusedAssignStaysSilent(): void {
            let field = createTemporaryObject(multiLineFieldComponent, root);
            verify(!!field, "Component exists");
            textEditedSpy.target = field;
            textEditedSpy.clear();
            field.text = "programmatic";
            compare(textEditedSpy.count, 0);
            compare(field.text, "programmatic");
        }

        function test_placeholderShowsWhenEmpty(): void {
            let field = createTemporaryObject(multiLineFieldComponent, root);
            verify(!!field, "Component exists");
            let placeholder = findChild(field, "placeholder");
            verify(!!placeholder, "Object exists");
            compare(placeholder.visible, true);
        }

        function test_placeholderHidesWithText(): void {
            let field = createTemporaryObject(multiLineFieldComponent, root);
            verify(!!field, "Component exists");
            let placeholder = findChild(field, "placeholder");
            verify(!!placeholder, "Object exists");
            field.text = "hello";
            compare(placeholder.visible, false);
        }

        function test_tabEntersAndLeavesTheField(): void {
            let chain = createTemporaryObject(chainComponent, root);
            verify(!!chain, "Component exists");
            chain.before.forceActiveFocus();
            keyClick(Qt.Key_Tab);
            tryCompare(chain.field, "editing", true);
            keyClick(Qt.Key_Tab);
            tryCompare(chain.after, "activeFocus", true);
            compare(chain.field.text, "");
            keyClick(Qt.Key_Backtab, Qt.ShiftModifier);
            tryCompare(chain.field, "editing", true);
            keyClick(Qt.Key_Backtab, Qt.ShiftModifier);
            tryCompare(chain.before, "activeFocus", true);
            compare(chain.field.text, "");
        }

        function test_menuEditsReportWithoutFocus(): void {
            let chain = createTemporaryObject(chainComponent, root);
            verify(!!chain, "Component exists");
            chain.field.text = "from the menu";
            textEditedSpy.target = chain.field;
            textEditedSpy.clear();
            chain.after.forceActiveFocus();
            compare(chain.field.editing, false);
            let menu = findChild(chain.field, "fieldMenuPopup");
            verify(!!menu, "Object exists");
            let actions = {};
            for (let i = 0; i < menu.count; ++i) {
                const action = menu.actionAt(i);
                if (action)
                    actions[action.text] = action;
            }
            actions["Select All"].trigger();
            actions["Cut"].trigger();
            compare(chain.field.text, "");
            compare(textEditedSpy.count, 1);
            compare(textEditedSpy.signalArguments[0][0], "");
            actions["Undo"].trigger();
            compare(chain.field.text, "from the menu");
            compare(textEditedSpy.count, 2);
            compare(textEditedSpy.signalArguments[1][0], "from the menu");
        }

        function test_theLastLineKeepsItsMargin(): void {
            const field = createTemporaryObject(multiLineFieldComponent, root, {
                text: "a\n".repeat(20)
            });
            field.height = field.implicitHeight;
            const edit = findChild(field, "input");
            verify(edit.height >= edit.implicitHeight, edit.height + " of " + edit.implicitHeight);
        }

        function test_aScreenReaderGetsThePurpose(): void {
            const field = createTemporaryObject(multiLineFieldComponent, root, {
                purpose: "Custom rules:"
            });
            compare(findChild(field, "input").Accessible.name, "Custom rules");
        }

        name: "MultiLineFieldTests"
        when: windowShown
    }
}
