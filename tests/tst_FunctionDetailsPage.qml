import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    width: 500
    height: 200

    FakeApp {
        id: fakeApp

        functionModel: FakeModel {
            property int revision: 0

            function details(path: string): var {
                return like("details", {
                    known: true,
                    code: "",
                    aliases: Array.from({
                        length: 200
                    }, (_, at) => "lib.alias" + at)
                });
            }

            of: "FunctionModel"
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
