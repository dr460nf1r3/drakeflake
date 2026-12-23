import QtQuick
import QtTest

import "../src/qml/pages/changes"

Item {
    id: root

    width: 600
    height: 300

    Component {
        id: rowComponent

        StagedRow {
            width: root.width
            key: "option:services.openssh.enable"
            kind: "option"
            name: "services.openssh.enable"
            change_type: "set"
            before: ""
            after: "true"
            check: ""
            check_message: ""
            priority: ""
            mode: ""
            host: ""
        }
    }

    SignalSpy {
        id: openedSpy

        signalName: "optionOpened"
    }

    TestCase {
        function test_enterOpensTheOption(): void {
            const row = createTemporaryObject(rowComponent, root);
            openedSpy.target = row;
            openedSpy.clear();
            root.forceActiveFocus();
            keyClick(Qt.Key_Tab);
            verify(row.visualFocus);
            keyClick(Qt.Key_Return);
            compare(openedSpy.count, 1);
        }

        name: "StagedRow"
        when: windowShown
    }
}
