import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    width: 500
    height: 200

    QtObject {
        id: fakeApp

        readonly property QtObject functionModel: QtObject {
            property int revision: 0

            function details(path: string): var {
                return {
                    known: true,
                    code: "",
                    aliases: Array.from({
                        length: 200
                    }, (_, at) => "lib.alias" + at)
                };
            }
        }
    }

    Component {
        id: pageComponent

        FunctionDetailsPage {
            app: fakeApp
            path: "lib.alpha"
            width: root.width
            height: root.height
        }
    }

    TestCase {
        function test_anAliasOpensAtItsTop(): void {
            const page = createTemporaryObject(pageComponent, root);
            const top = page.flickable.contentY;
            tryVerify(() => page.flickable.contentHeight > 500);
            page.flickable.contentY = top + 300;
            page.path = "lib.beta";
            compare(page.flickable.contentY, top);
        }

        name: "FunctionDetailsPage"
        when: windowShown
    }
}
