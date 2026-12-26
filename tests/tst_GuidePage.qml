import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    function sections(count: int): var {
        const names = Array.from(Array(count).keys());
        return names.map(name => ({
                    kind: "heading",
                    level: 2,
                    text: "Part " + name,
                    anchor: "part-" + name
                }));
    }

    width: 600
    height: 400

    FakeModel {
        id: fakeDocs

        function page(file: string): var {
            return fakeDocs.like("page", {
                file: file,
                title: file,
                blocks: root.sections(file === "long.md" ? 200 : 30)
            });
        }

        of: "DocsModel"
    }

    FakeApp {
        id: fakeApp

        docsModel: fakeDocs
    }

    Component {
        id: pageComponent

        GuidePage {
            width: root.width
            height: root.height
            app: fakeApp
        }
    }

    TestCase {
        function topOf(page: var, anchor: string): real {
            return findChild(page, "guideBlocks").headingItem(anchor).mapToItem(page, 0, 0).y;
        }

        function test_an_anchor_opens_from_the_end_of_a_longer_page(): void {
            const page = createTemporaryObject(pageComponent, root);
            page.open("long.md", "part-180");
            tryCompare(page, "settling", false);
            verify(page.flickable.contentY > 0);
            page.open("short.md", "part-10");
            wait(100);
            tryCompare(page, "settling", false);
            const top = topOf(page, "part-10");
            verify(top >= 0 && top < 100, "the heading is at " + top);
        }

        name: "GuidePage"
        when: windowShown
    }
}
