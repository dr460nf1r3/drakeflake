import QtQuick
import QtQuick.Layouts
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/components"

Item {
    id: root

    width: 1300
    height: 400

    Component {
        id: messageComponent

        ColumnLayout {
            readonly property alias message: message

            width: root.width

            InlineMessage {
                id: message

                Layout.fillWidth: true
                visible: true
                text: "word ".repeat(28)

                actions: Kirigami.Action {
                    text: "Close"
                    icon.name: "dialog-close"
                    displayHint: Kirigami.DisplayHint.IconOnly
                }
            }
        }
    }

    TestCase {
        function test_theButtonsStayBelowTheText_data(): var {
            return [
                {
                    tag: "from the start",
                    widths: [425]
                },
                {
                    tag: "narrower",
                    widths: [1300, 425]
                },
                {
                    tag: "back and forth",
                    widths: [425, 1300, 425]
                }
            ];
        }

        function test_theButtonsStayBelowTheText(data: var): void {
            root.width = data.widths[0];
            const message = createTemporaryObject(messageComponent, root).message;
            for (const width of data.widths) {
                root.width = width;
                wait(300);
            }

            const parts = Array.from(message.contentItem.children);
            const label = parts.find(item => item.lineCount !== undefined);
            const buttons = parts.find(item => item.actions !== undefined);
            verify(label.lineCount > 1);
            tryVerify(() => buttons.y >= label.y + label.height, 1000, "the buttons start at " + buttons.y + " beside " + label.height + " of text");
            verify(!message.showCloseButton);
            const line = label.height / label.lineCount;
            verify(Math.abs(parts[0].y + parts[0].height / 2 - (label.y + line / 2)) <= 1.5, "the icon is at " + parts[0].y);
        }

        name: "InlineMessage"
        when: windowShown
    }
}
