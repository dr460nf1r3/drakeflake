import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/components"
import "../src/qml/main"

Item {
    id: root

    width: 100
    height: 100

    Kirigami.ApplicationWindow {
        id: window

        property var settingsModel: ({
                show_terms: true
            })
        property var systemModel: ({
                kind: "nixos"
            })
        property bool setupOpen: false

        width: 900
        height: 600
        visible: true
        pageStack.globalToolBar.style: Kirigami.ApplicationHeaderStyle.ToolBar
    }

    Component {
        id: pageComponent

        Kirigami.Page {
            property alias field: priority

            title: "Inputs"

            FieldLabel {
                id: priority

                text: "Priority:"
                term: "priority"
            }
        }
    }

    Component {
        id: titleComponent

        PageTitle {
        }
    }

    TestCase {
        property var first: null
        property var second: null

        function init(): void {
            failOnWarning(/Unable to assign|TypeError/);
            first = createPage();
            second = createPage();
        }

        function cleanup(): void {
            window.pageStack.clear();
            first.destroy();
            second.destroy();
        }

        function createPage(): var {
            const page = pageComponent.createObject(window.pageStack);
            titleComponent.createObject(page, {
                page: page,
                term: "input"
            }).attach();
            return page;
        }

        function mark(page: var): var {
            return findChild(page.globalToolBarItem, "term-input");
        }

        // The app keeps its section pages and swaps them in the first column.
        function test_a_page_comes_and_goes_without_a_warning(): void {
            window.pageStack.push(first);
            tryVerify(() => mark(first) !== null);
            window.pageStack.replace(second);
            tryVerify(() => mark(second) !== null);
            window.pageStack.replace(first);
            tryVerify(() => mark(first) !== null && mark(first).visible);
            compare(findChild(first.globalToolBarItem, "pageTitle").text, "Inputs");
        }

        function test_a_page_leaves_after_a_word_was_explained(): void {
            window.pageStack.push(first);
            tryVerify(() => mark(first) !== null);
            const words = [mark(first), findChild(first.field, "term-priority")];
            for (const word of words) {
                word.clicked();
                tryCompare(word.popup, "opened", true);
                word.popup.close();
                tryCompare(word.popup, "visible", false);
            }
            window.pageStack.replace(second);
            wait(300);
        }

        name: "PageTitle"
        when: windowShown
    }
}
