import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/components"

Item {
    id: root

    width: 400
    height: 200

    Component {
        id: fieldComponent

        SearchField {
            width: 200
        }
    }

    Component {
        id: pickerComponent

        FilterPicker {
        }
    }

    SignalSpy {
        id: accepted

        signalName: "accepted"
    }

    TestCase {
        function test_theClearButtonEmptiesTheField(): void {
            const field = createTemporaryObject(fieldComponent, root);
            const button = findChild(field, "clearSearch");
            accepted.target = field;
            verify(!button.visible);

            field.text = "ssh";
            verify(button.visible);
            verify(field.rightPadding >= button.width);
            waitForRendering(field);
            mouseClick(button);
            compare(field.text, "");
            compare(accepted.count, 1);
            verify(!button.visible);
        }

        function test_aFieldGoesAwayWithoutAnError_data(): list<var> {
            return [
                {
                    tag: "field",
                    component: fieldComponent
                },
                {
                    tag: "picker",
                    component: pickerComponent
                }
            ];
        }

        function test_aFieldGoesAwayWithoutAnError(data: var): void {
            failOnWarning(/TypeError/);
            const item = data.component.createObject(root);
            waitForRendering(item);
            item.destroy();
            wait(50);
        }

        name: "SearchField"
        when: windowShown
    }
}
