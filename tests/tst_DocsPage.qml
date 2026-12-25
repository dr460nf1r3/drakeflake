import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages"

Item {
    id: root

    width: 700
    height: 500

    FakeApp {
        id: fakeApp

        docsModel: FakeModel {
            function contents(): var {
                return like("contents", {
                    error: "",
                    entries: ["alpha", "beta", "gamma"].map(name => ({
                                part: "",
                                title: name,
                                file: name + ".md"
                            }))
                });
            }

            of: "DocsModel"
        }
    }

    Component {
        id: pageComponent

        DocsPage {
            app: fakeApp
            currentFile: "gamma.md"
            width: root.width
            height: root.height
        }
    }

    TestCase {
        function marked(list: var): var {
            return [0, 1, 2].filter(at => list.itemAtIndex(at).children.some(child => child instanceof Controls.ItemDelegate && child.highlighted));
        }

        function test_theKeyboardMarksTheChapterItOpens(): void {
            const page = createTemporaryObject(pageComponent, root);
            const list = findChild(page, "docsContents");
            tryVerify(() => list.itemAtIndex(2) !== null);
            compare(list.currentIndex, -1);
            compare(marked(list), [2]);
            list.forceActiveFocus();
            keyClick(Qt.Key_Down);
            keyClick(Qt.Key_Down);
            compare(marked(list), [1]);
            keyClick(Qt.Key_Return);
            compare(fakeApp.shownOf("doc"), ["beta.md"]);
        }

        name: "DocsPage"
        when: windowShown
    }
}
