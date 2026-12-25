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

        Kirigami.Page {}
    }
}
