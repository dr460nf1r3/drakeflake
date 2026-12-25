import QtQuick
import QtTest
import org.kde.kirigami as Kirigami
import "../src/qml/main/helpers.js" as Helpers

TestCase {
    id: test

    function test_closingManyPagesLogsNoError(): void {
        failOnWarning(/TypeError/);

        const window = createTemporaryObject(windowComponent, test);

        for (let count = 0; count < 5; count++)
            window.pageStack.push(pageComponent);

        // The error needs the headers, which load later.
        wait(300);
        Helpers.popToFirst(window.pageStack);
        compare(window.pageStack.depth, 1);
    }

    function test_aPageOpenedAgainIsInView(): void {
        const window = createTemporaryObject(windowComponent, test, {
            width: 1000
        });
        const stack = window.pageStack;
        const open = () => {
            Helpers.push(stack, pageComponent);
            wait(600);
            const last = stack.items[stack.depth - 1];
            const right = last.mapToItem(stack, last.width, 0).x;
            verify(right <= stack.width, "page " + stack.depth + " ends at " + right + " of " + stack.width);
        };

        stack.push(pageComponent);
        open();
        open();
        open();
        Helpers.popTo(stack, stack.items[1]);
        wait(600);
        open();
    }

    name: "ClosePages"
    when: windowShown

    Component {
        id: windowComponent

        Kirigami.ApplicationWindow {
            width: 1600
            height: 1000
            visible: true
            pageStack.globalToolBar.style: Kirigami.ApplicationHeaderStyle.ToolBar
            pageStack.globalToolBar.showNavigationButtons: Kirigami.ApplicationHeaderStyle.ShowBackButton
        }
    }

    Component {
        id: pageComponent

        Kirigami.Page {
        }
    }
}
