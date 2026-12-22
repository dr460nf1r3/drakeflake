import QtQuick
import QtTest

import "../src/qml/components"

TestCase {
    id: testCase

    function test_copyReachesTheClipboardAndForgetsTheText(): void {
        const clipboard = createTemporaryObject(clipboardComponent, testCase);
        const field = createTemporaryObject(fieldComponent, testCase);
        clipboard.copyText("lib.strings.concatStrings");
        compare(clipboard.text, "");
        field.paste();
        compare(field.text, "lib.strings.concatStrings");
    }

    name: "Clipboard"
    when: windowShown

    Component {
        id: clipboardComponent

        Clipboard {
        }
    }

    Component {
        id: fieldComponent

        TextEdit {
        }
    }
}
