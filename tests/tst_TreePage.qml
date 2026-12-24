import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages"

Item {
    id: root

    function applicationWindow(): var {
        return {
            overlay: root.Controls.Overlay.overlay
        };
    }

    width: 800
    height: 600

    QtObject {
        id: fakeOptions

        property int revision: 0
        property int size: 2
        property bool values_ready: true
        property string error: ""
        property var searches: []

        function top(query: string, limit: int): var {
            fakeOptions.searches.push(query);
            return {
                rows: []
            };
        }
    }

    ListModel {
        id: fakeTree

        property bool all_open: false
        property bool tree_building: false

        function open_tree(): void {
        }
    }

    QtObject {
        id: fakeApp

        readonly property bool vibrancy: false
        readonly property var optionModel: fakeOptions
        readonly property var homeModel: ({
                size: 0
            })
        readonly property var treeModel: fakeTree
        readonly property var systemModel: ({
                home_users: [],
                home_user: "",
                target_error: "",
                busy: false
            })
    }

    Component {
        id: pageComponent

        TreePage {
            app: fakeApp
            anchors.fill: parent
        }
    }

    TestCase {
        function test_aWordIsSearchedOnce(): void {
            const page = createTemporaryObject(pageComponent, root);
            page.focusSearch();
            for (const key of "alpha")
                keyClick(key);
            compare(fakeOptions.searches, []);
            tryCompare(page, "query", "alpha");
            compare(fakeOptions.searches, ["alpha"]);
        }

        name: "TreePage"
        when: windowShown
    }
}
