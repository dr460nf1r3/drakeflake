import QtQuick
import QtTest

import "../src/qml/pages/options"

Item {
    id: root

    width: 500
    height: 100

    QtObject {
        id: fakeApp

        property var shown: []

        function showSection(name: string): void {
            fakeApp.shown = fakeApp.shown.concat([name]);
        }
    }

    Component {
        id: viewsComponent

        OptionViews {
            app: fakeApp
            current: "tree"
            width: root.width
        }
    }

    TestCase {
        function markedSections(views: var): var {
            const marked = [];
            for (const child of views.children) {
                if (child.highlighted === true)
                    marked.push(child.modelData.section);
            }
            return marked;
        }

        function button(views: var, section: string): var {
            for (const child of views.children) {
                if (child.modelData !== undefined && child.modelData.section === section)
                    return child;
            }
            return null;
        }

        function init(): void {
            fakeApp.shown = [];
        }

        function test_aClickOpensTheViewAndKeepsTheMarkOfThisPage(): void {
            const views = createTemporaryObject(viewsComponent, root);
            compare(markedSections(views), ["tree"]);

            mouseClick(button(views, "configured"));
            compare(fakeApp.shown, ["configured"]);
            compare(markedSections(views), ["tree"]);
        }

        name: "OptionViews"
        when: windowShown
    }
}
