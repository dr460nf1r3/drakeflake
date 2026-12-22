import QtQuick
import QtTest

import "../src/qml/components"

Item {
    id: root

    width: 400
    height: 200

    Component {
        id: fieldComponent

        DebouncedSearchField {
            width: 300
        }
    }

    Component {
        id: quietComponent

        DebouncedSearchField {
            width: 300
            focusOnCreate: false
        }
    }

    SignalSpy {
        id: editedSpy

        signalName: "queryEdited"
    }

    SignalSpy {
        id: changedSpy

        signalName: "queryCommitted"
    }

    TestCase {
        function watch(field: var): void {
            editedSpy.target = field;
            changedSpy.target = field;
            editedSpy.clear();
            changedSpy.clear();
        }

        function test_typingReportsAtOnceAndSearchesLater(): void {
            const field = createTemporaryObject(fieldComponent, root);
            tryCompare(field, "activeFocus", true);
            watch(field);
            keyClick(Qt.Key_A);
            compare(editedSpy.count, 1);
            compare(editedSpy.signalArguments[0][0], "a");
            compare(changedSpy.count, 0);
            verify(field.pending);
            tryCompare(changedSpy, "count", 1);
            compare(changedSpy.signalArguments[0][0], "a");
            verify(!field.pending);
        }

        function test_acceptSearchesAtOnceAndStopsTheTimer(): void {
            const field = createTemporaryObject(fieldComponent, root);
            tryCompare(field, "activeFocus", true);
            watch(field);
            keyClick(Qt.Key_B);
            field.accepted();
            compare(changedSpy.count, 1);
            verify(!field.pending);
            wait(300);
            compare(changedSpy.count, 1);
        }

        function test_settingTextFromOutsideStaysSilent(): void {
            const field = createTemporaryObject(fieldComponent, root);
            watch(field);
            field.text = "restored";
            wait(300);
            compare(editedSpy.count, 0);
            compare(changedSpy.count, 0);
        }

        function test_focusOnCreateCanBeTurnedOff(): void {
            const field = createTemporaryObject(quietComponent, root);
            wait(50);
            verify(!field.activeFocus);
        }

        name: "DebouncedSearchField"
        when: windowShown
    }
}
