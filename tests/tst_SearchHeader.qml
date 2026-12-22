import QtQuick
import QtTest
import QtQuick.Controls
import org.kde.kirigami as Kirigami

import "../src/qml/components"

Item {
    id: root

    width: 600
    height: 400

    Component {
        id: headerComponent

        SearchHeader {
            width: 400
            clear: false

            Label {
                objectName: "firstRow"
                text: "first"
            }

            Label {
                objectName: "secondRow"
                text: "second"
            }
        }
    }

    TestCase {
        function test_rowsStackInTheContentColumn(): void {
            const header = createTemporaryObject(headerComponent, root);
            verify(!!header);
            const first = findChild(header, "firstRow");
            const second = findChild(header, "secondRow");
            compare(first.parent, header.contentItem);
            compare(second.parent, header.contentItem);
            tryVerify(() => second.y > first.y);
        }

        function test_clearMakesTheBackgroundTransparent(): void {
            const header = createTemporaryObject(headerComponent, root);
            compare(header.background.color, header.Kirigami.Theme.backgroundColor);
            header.clear = true;
            compare(header.background.color, Qt.rgba(0, 0, 0, 0));
        }

        name: "SearchHeaderTests"
        when: windowShown
    }
}
