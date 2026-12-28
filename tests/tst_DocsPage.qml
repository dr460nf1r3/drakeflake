import QtQuick
import QtQuick.Controls as Controls
import QtTest
import org.kde.kirigami as Kirigami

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

            function matches(query: string): var {
                return "deep in the text".includes(query) ? ["beta.md"] : [];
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
        function init(): void {
            fakeApp.shown = [];
        }

        function marked(list: var): var {
            return [0, 1, 2].filter(at => list.itemAtIndex(at).children.some(child => child instanceof Controls.ItemDelegate && child.marked));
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

        function test_aPressedChapterIsFilledLikeTheSidebar(): void {
            const page = createTemporaryObject(pageComponent, root);
            const list = findChild(page, "docsContents");
            tryVerify(() => list.itemAtIndex(2) !== null);
            const chapter = at => list.itemAtIndex(at).children.find(child => child instanceof Controls.ItemDelegate);
            const accent = chapter(0).Kirigami.Theme.highlightColor;
            verify(Qt.colorEqual(chapter(2).background.color, accent), "the open chapter");
            verify(!Qt.colorEqual(chapter(0).background.color, accent));

            mousePress(chapter(0));
            verify(Qt.colorEqual(chapter(0).background.color, accent), "the pressed chapter");
            mouseRelease(chapter(0));
        }

        function test_theSearchReadsThePagesToo(): void {
            const page = createTemporaryObject(pageComponent, root);
            const files = () => page.filtered.map(entry => entry.file);
            page.query = "ALPHA";
            compare(files(), ["alpha.md"]);
            page.query = "deep in";
            compare(files(), ["beta.md"]);
            verify(!findChild(page, "docsPlaceholder").visible);
            page.query = "nowhere";
            compare(files(), []);
            verify(findChild(page, "docsPlaceholder").visible);
        }

        name: "DocsPage"
        when: windowShown
    }
}
