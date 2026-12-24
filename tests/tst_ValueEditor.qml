import QtQuick
import QtTest

import "../src/qml/components"

Item {
    id: root

    width: 800
    height: 600

    Component {
        id: valueEditorComponent

        ValueEditor {
            width: 400
            height: 300
        }
    }

    SignalSpy {
        id: editedSpy

        signalName: "edited"
    }

    TestCase {
        function test_kindDefaultsToRaw(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({});
            compare(editor.kind, "raw");
        }

        function test_kindReflectsInfo(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "bool"
                });
            compare(editor.kind, "bool");
        }

        function test_nullableDefaultsFalse(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "string"
                });
            compare(editor.nullable, false);
            compare(editor.isNull, false);
        }

        function test_isNullWhenNullableAndNullText(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "string",
                    nullable: true
                });
            editor.text = "null";
            compare(editor.nullable, true);
            compare(editor.isNull, true);
        }

        function test_isNullFalseForOtherText(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "string",
                    nullable: true
                });
            editor.text = "hello";
            compare(editor.isNull, false);
        }

        function test_spinnableIntRange(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "int",
                    min: 0,
                    max: 100
                });
            compare(editor.spinnable, true);
        }

        function test_spinnableFalseWithoutBounds(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "int"
                });
            compare(editor.spinnable, false);
        }

        function test_spinnableFalseOutside32Bit(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "int",
                    min: -3000000000,
                    max: 3000000000
                });
            compare(editor.spinnable, false);
        }

        function test_spinnableFalseForNonInt(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "float",
                    min: 0,
                    max: 100
                });
            compare(editor.spinnable, false);
        }

        function test_nullCheckReportsNull(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "string",
                    nullable: true
                });
            editor.text = "hello";
            let nullCheck = findChild(editor, "nullCheck");
            verify(!!nullCheck, "Object exists");
            let field = findChild(editor, "valueField");
            verify(!!field, "Object exists");
            verify(waitForRendering(editor));
            editedSpy.target = editor;
            editedSpy.clear();
            mouseClick(nullCheck);
            tryCompare(editedSpy, "count", 1);
            compare(editedSpy.signalArguments[0][0], "null");
            compare(field.text, "hello");
            editor.text = "null";
            compare(field.enabled, false);
            compare(field.text, "");
        }

        function test_boolCheckReports(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "bool"
                });
            editor.text = "false";
            let boolCheck = findChild(editor, "boolCheck");
            verify(!!boolCheck, "Object exists");
            editedSpy.target = editor;
            editedSpy.clear();
            verify(waitForRendering(editor));
            mouseClick(boolCheck);
            tryCompare(editedSpy, "count", 1);
            compare(editedSpy.signalArguments[0][0], "true");
        }

        function test_spinBoxReportsValue(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "int",
                    min: 0,
                    max: 100
                });
            editor.text = "5";
            let spin = findChild(editor, "intSpin");
            verify(!!spin, "Object exists");
            editedSpy.target = editor;
            editedSpy.clear();
            verify(waitForRendering(editor));
            mouseClick(spin.up.indicator);
            tryCompare(editedSpy, "count", 1);
            compare(editedSpy.signalArguments[0][0], "6");
            tryCompare(spin, "value", 6);
        }

        function test_enumActivatedReports(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "enum",
                    choices: ["a", "b"]
                });
            editor.text = "a";
            let enumCombo = findChild(editor, "enumCombo");
            verify(!!enumCombo, "Object exists");
            editedSpy.target = editor;
            editedSpy.clear();
            verify(waitForRendering(editor));
            enumCombo.open();
            tryCompare(enumCombo, "popupOpen", true);
            keyClick(Qt.Key_Down);
            keyClick(Qt.Key_Return);
            tryCompare(editedSpy, "count", 1);
            compare(editedSpy.signalArguments[0][0], "b");
        }

        function test_textFieldMirrorsEditorText(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "string"
                });
            editor.text = "hello";
            let field = findChild(editor, "valueField");
            verify(!!field, "Object exists");
            compare(field.text, "hello");
        }

        function test_areaMirrorsEditorText(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "raw"
                });
            editor.text = '{ a = 1; }';
            let area = findChild(editor, "area");
            verify(!!area, "Object exists");
            compare(area.text, '{ a = 1; }');
        }

        function test_isNullNeedsNullable(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "string"
                });
            editor.text = "null";
            compare(editor.isNull, false);
        }

        function test_spinnableNeedsBothBounds(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "int",
                    min: 0
                });
            compare(editor.spinnable, false);
        }

        function test_spinnable32BitBounds(): void {
            let editor = createTemporaryObject(valueEditorComponent, root);
            verify(!!editor, "Component exists");
            editor.info = ({
                    kind: "int",
                    min: -2147483647,
                    max: 2147483647
                });
            compare(editor.spinnable, true);
            editor.info = ({
                    kind: "int",
                    min: -2147483648,
                    max: 2147483647
                });
            compare(editor.spinnable, false);
        }

        function edited(info: var, text: string): var {
            const editor = createTemporaryObject(valueEditorComponent, root, {
                info: info,
                text: text
            });
            editor.edited.connect(text => editor.text = text);
            verify(waitForRendering(editor));
            return editor;
        }

        function test_aWordCanStartWithNull_data(): var {
            return [
                {
                    tag: "string",
                    input: "valueField"
                },
                {
                    tag: "lines",
                    input: "area"
                }
            ];
        }

        function test_aWordCanStartWithNull(data: var): void {
            const editor = edited({
                kind: data.tag === "string" ? "string" : "text",
                nullable: true
            }, "");
            const input = findChild(editor, data.input);
            mouseClick(input);
            for (const key of "null")
                keyClick(key);
            verify(!editor.isNull);
            for (const key of "mailer")
                keyClick(key);
            compare(editor.text, "nullmailer");
            compare(input.text, "nullmailer");
        }

        function test_theWordNullIsUnsetOnceTheFieldIsLeft(): void {
            const editor = edited({
                kind: "string",
                nullable: true
            }, "");
            mouseClick(findChild(editor, "valueField"));
            for (const key of "null")
                keyClick(key);
            findChild(editor, "nullCheck").forceActiveFocus();
            verify(editor.isNull);
            verify(findChild(editor, "nullCheck").checked);
        }

        function test_untickingNullEntersTheMinimum(): void {
            const editor = edited({
                kind: "int",
                min: 0,
                max: 65535,
                nullable: true
            }, "null");
            mouseClick(findChild(editor, "nullCheck"));
            compare(editor.text, "0");
            compare(findChild(editor, "intSpin").displayText, "0");
        }

        function test_anUnknownNumberIsBlankAndItsMinimumCanBeTyped(): void {
            const editor = edited({
                kind: "int",
                min: 0,
                max: 65535
            }, "");
            const spin = findChild(editor, "intSpin");
            compare(spin.displayText, "");
            mouseClick(spin.contentItem);
            keyClick("0");
            keyClick(Qt.Key_Return);
            compare(editor.text, "0");
            compare(spin.displayText, "0");
        }

        name: "ValueEditorTests"
        when: windowShown
    }
}
