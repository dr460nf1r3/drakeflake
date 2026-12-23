import QtQuick
import QtTest

import "../src/qml/components"

Item {
    id: root

    width: 400
    height: 200

    Component {
        id: labelComponent

        LinkLabel {
            width: 300
        }
    }

    SignalSpy {
        id: linkSpy

        signalName: "linkActivated"
    }

    TestCase {
        function test_theKeyboardFollowsTheLink(): void {
            const label = createTemporaryObject(labelComponent, root, {
                url: "https://example.org/a",
                text: "Locked at <a href=\"https://example.org/a\">abc &amp; d</a>"
            });
            verify(label.activeFocusOnTab);
            compare(label.Accessible.role, Accessible.Link);
            compare(label.Accessible.name, "Locked at abc & d");

            linkSpy.target = label;
            linkSpy.clear();
            verify(!findChild(label, "focusFrame").visible);
            label.forceActiveFocus(Qt.TabFocusReason);
            verify(findChild(label, "focusFrame").visible);
            keyClick(Qt.Key_Return);
            compare(linkSpy.count, 1);
            compare(linkSpy.signalArguments[0][0], "https://example.org/a");
        }

        function test_textWithoutALinkIsSkipped(): void {
            const label = createTemporaryObject(labelComponent, root, {
                text: "abc"
            });
            verify(!label.activeFocusOnTab);
            compare(label.Accessible.role, Accessible.StaticText);
        }

        name: "LinkLabel"
        when: windowShown
    }
}
