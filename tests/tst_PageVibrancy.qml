import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/main"

Item {
    id: root

    property bool vibrant: false

    width: 400
    height: 300

    Component {
        id: pageComponent

        Kirigami.Page {
        }
    }

    Component {
        id: vibrancyComponent

        PageVibrancy {
            active: root.vibrant
        }
    }

    TestCase {
        function init(): void {
            root.vibrant = false;
        }

        function test_backgroundComesBackWhenVibrancyEnds(): void {
            const vibrancy = createTemporaryObject(vibrancyComponent, root);
            const page = createTemporaryObject(pageComponent, root);
            const original = page.background;
            verify(original !== null);

            vibrancy.track(page);
            compare(page.background, original);

            for (let round = 0; round < 2; round++) {
                root.vibrant = true;
                vibrancy.applyAll();
                compare(page.background, null);

                root.vibrant = false;
                vibrancy.applyAll();
                compare(page.background, original);
            }
        }

        function test_trackingTwiceKeepsTheFirstBackground(): void {
            root.vibrant = true;
            const vibrancy = createTemporaryObject(vibrancyComponent, root);
            const page = createTemporaryObject(pageComponent, root);
            const original = page.background;

            vibrancy.track(page);
            vibrancy.track(page);
            compare(page.background, null);

            root.vibrant = false;
            vibrancy.applyAll();
            compare(page.background, original);
        }

        function test_toolbarFillsAreRestored(): void {
            const vibrancy = createTemporaryObject(vibrancyComponent, root);
            const fill = createTemporaryQmlObject("import QtQuick; Rectangle { color: \"red\"; Rectangle { color: \"blue\" } }", root);
            const fills = [];

            vibrancy.clearFills(fill, fills);
            vibrancy.clearFills(fill, fills);
            compare(fills.length, 2);
            compare(fill.color, Qt.color("transparent"));
            compare(fills[0].color, Qt.color("red"));
        }

        name: "PageVibrancy"
        when: windowShown
    }
}
