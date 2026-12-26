import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/components"

Item {
    id: root

    width: 100
    height: 100

    Component {
        id: windowComponent

        Kirigami.ApplicationWindow {
            id: window

            property bool vibrancy: false
            readonly property alias card: card

            width: 400
            height: 300
            visible: true

            Card {
                id: card

                width: 200
                height: 100
            }
        }
    }

    TestCase {
        function test_aCardLetsATranslucentWindowThrough(): void {
            const window = createTemporaryObject(windowComponent, root);
            compare(window.card.background.color.a, 1);
            window.vibrancy = true;
            verify(window.card.background.color.a < 0.5);
            compare(window.card.background.shadow.size, 0);
        }

        name: "Card"
        when: windowShown
    }
}
