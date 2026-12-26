import QtQuick
import QtQuick.Controls as Controls
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/main"

Item {
    id: root

    width: 100
    height: 100

    Component {
        id: windowComponent

        Kirigami.ApplicationWindow {
            id: window

            property bool setupOpen: false
            property string typed: ""
            readonly property alias entry: entry
            readonly property alias button: button
            readonly property alias field: field
            readonly property Kirigami.Page first: Kirigami.Page {
                function typeIn(text: string): void {
                    window.typed += text;
                }

                Controls.TextField {
                    id: field
                }
            }
            readonly property Kirigami.Page second: Kirigami.Page {
                Controls.Button {
                    id: button
                }
            }

            width: 800
            height: 400
            visible: true
            pageStack.initialPage: window.first

            globalDrawer: Kirigami.GlobalDrawer {
                modal: false

                Controls.ItemDelegate {
                    id: entry

                    text: "Overview"
                }
            }

            TypeAhead {
                app: window
            }
        }
    }

    TestCase {
        function opened(): var {
            const window = createTemporaryObject(windowComponent, root);
            window.requestActivate();
            tryVerify(() => window.active && window.pageStack.currentItem === window.first);
            verify(waitForRendering(window.contentItem));
            return window;
        }

        function test_textTypedAtTheStartReachesThePage(): void {
            const window = opened();
            keyClick("s");
            keyClick("S");
            compare(window.typed, "sS");
        }

        function test_textTypedAfterAClickInTheSidebarReachesThePage(): void {
            const window = opened();
            window.entry.forceActiveFocus(Qt.MouseFocusReason);
            keyClick("h");
            compare(window.typed, "h");
            keyClick("h", Qt.ControlModifier);
            keyClick(Qt.Key_Down);
            keyClick(Qt.Key_Space);
            compare(window.typed, "h");
        }

        function test_aFieldAndAnotherPageKeepTheirText(): void {
            const window = opened();
            window.field.forceActiveFocus();
            tryVerify(() => window.field.activeFocus);
            keyClick("f");
            compare([window.field.text, window.typed], ["f", ""]);

            window.pageStack.replace(window.second);
            window.button.forceActiveFocus();
            keyClick("f");
            compare(window.typed, "");
        }

        name: "TypeAhead"
        when: windowShown
    }
}
