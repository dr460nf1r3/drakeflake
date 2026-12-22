import QtQuick
import QtTest

import "../src/qml/pages/docs"

Item {
    id: root

    width: 600
    height: 600

    QtObject {
        id: fakeApp

        property string highlightTheme: ""

        function guideText(text: string): string {
            return text;
        }
    }

    Component {
        id: blocksComponent

        GuideBlocks {
            width: 500
            app: fakeApp
            blocks: [
                {
                    kind: "heading",
                    level: 2,
                    text: "Start",
                    anchor: "start"
                },
                {
                    kind: "text",
                    text: "Some words"
                },
                {
                    kind: "code",
                    text: "{ }",
                    language: "nix"
                },
                {
                    kind: "note",
                    tone: "warning",
                    text: "Careful"
                },
                {
                    kind: "heading",
                    level: 2,
                    text: "Next",
                    anchor: "next"
                }
            ]
        }
    }

    TestCase {
        function test_eachKindGetsItsItem(): void {
            let guide = createTemporaryObject(blocksComponent, root);
            verify(!!guide, "Component exists");
            verify(!!findChild(guide, "guide-text"));
            verify(!!findChild(guide, "guide-code"));
            compare(findChild(guide, "guide-note").warning, true);
            compare(findChild(guide, "guide-image"), null);
        }

        function test_headingItemFindsTheAnchor(): void {
            let guide = createTemporaryObject(blocksComponent, root);
            compare(guide.headingItem("next").text, "Next");
            compare(guide.headingItem("missing"), null);
        }

        name: "GuideBlocksTests"
        when: windowShown
    }
}
