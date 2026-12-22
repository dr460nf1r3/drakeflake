import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/components"

Item {
    id: root

    Component {
        id: buttonComponent

        LabelButton {
            text: "Apply"
            icon.name: "dialog-ok-apply"
        }
    }

    TestCase {
        function test_iconMatchesTheLabelSize(): void {
            const button = createTemporaryObject(buttonComponent, root);
            compare(button.icon.width, Kirigami.Units.iconSizes.sizeForLabels);
            compare(button.icon.height, Kirigami.Units.iconSizes.sizeForLabels);
        }

        name: "LabelButtonTests"
    }
}
