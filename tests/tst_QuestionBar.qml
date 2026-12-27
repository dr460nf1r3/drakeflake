import QtQuick
import QtQuick.Controls
import QtTest

import "../src/qml/main"

Item {
    id: root

    width: 600
    height: 300

    FakeModel {
        id: fakeConsole

        property string prompt: ""
        property string prompt_core: ""
        property bool prompt_password: false
        property var answers: []

        function answer(value: string): void {
            fakeConsole.answers.push(value);
            fakeConsole.prompt = "";
        }

        function answer_yes(): void {
            fakeConsole.answer("yes");
        }

        function answer_no(): void {
            fakeConsole.answer("no");
        }

        function answer_password(text: string): void {
            fakeConsole.answer(text);
        }

        of: "ConsoleModel"
        helpers: ["answers", "answer"]
    }

    TextField {
        id: search

        y: 200
    }

    Component {
        id: barComponent

        QuestionBar {
            width: root.width
            consoleModel: fakeConsole
        }
    }

    TestCase {
        property var bar: null

        function init(): void {
            fakeConsole.prompt = "";
            fakeConsole.prompt_core = "";
            fakeConsole.prompt_password = false;
            fakeConsole.answers = [];
            root.forceActiveFocus();
            bar = createTemporaryObject(barComponent, root);
            verify(!bar.visible);
        }

        function ask(password: bool, text: string): void {
            fakeConsole.prompt_password = password;
            fakeConsole.prompt = text;
            verify(bar.visible);
        }

        function test_aQuestionIsAnsweredInPlace(): void {
            ask(false, "Delete <b>3</b>? [y/N]");
            const message = findChild(bar, "questionMessage");
            verify(message.visible);
            verify(message.text.includes("&lt;b&gt;"), message.text);
            message.actions[1].trigger();
            compare(fakeConsole.answers, ["no"]);
            verify(bar.visible, "the page moves up below the pointer");
            verify(message.text.includes("Delete"), message.text);
            message.actions[0].trigger();
            compare(fakeConsole.answers, ["no"]);
            tryVerify(() => !bar.visible);
        }

        function test_thePasswordFieldTakesTheKeyboard(): void {
            ask(true, "[sudo] password for alice:");
            verify(!findChild(bar, "questionMessage").visible);
            const field = findChild(bar, "passwordAnswer");
            tryCompare(field, "activeFocus", true);
            keyClick(Qt.Key_Return);
            compare(fakeConsole.answers, []);
            keyClick("x");
            keyClick(Qt.Key_Return);
            compare(fakeConsole.answers, ["x"]);
            compare(field.text, "");
        }

        function test_typingElsewhereKeepsTheFocus(): void {
            search.forceActiveFocus();
            ask(true, "Password:");
            wait(50);
            verify(search.activeFocus);
        }

        name: "QuestionBar"
        when: windowShown
    }
}
