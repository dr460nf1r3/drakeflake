import QtQuick
import QtTest

import "../src/qml/pages/options"

Item {
    id: root

    width: 500
    height: 100

    FakeApp {
        id: fakeApp
    }

    Component {
        id: viewsComponent

        OptionViews {
            app: fakeApp
            current: "tree"
            width: root.width
        }
    }

    Component {
        id: homeViewsComponent

        HomeViews {
            app: fakeApp
            current: "hometree"
            width: root.width
        }
    }

    TestCase {
        function markedSections(views: var): var {
            const marked = [];
            for (const child of views.children) {
                if (child.highlighted === true)
                    marked.push(child.modelData.name);
            }
            return marked;
        }

        function button(views: var, section: string): var {
            for (const child of views.children) {
                if (child.modelData !== undefined && child.modelData.name === section)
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
            compare(fakeApp.shownOf("section"), ["configured"]);
            compare(markedSections(views), ["tree"]);
        }

        function test_theViewsOfHomeManagerStayInItsSection(): void {
            const views = createTemporaryObject(homeViewsComponent, root);
            compare(markedSections(views), ["hometree"]);
            mouseClick(button(views, "home"));
            compare(fakeApp.shownOf("section"), ["home"]);
        }

        name: "OptionViews"
        when: windowShown
    }
}
