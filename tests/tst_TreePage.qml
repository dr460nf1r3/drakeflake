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

    FakeModel {
        id: fakeOptions

        property int revision: 0
        property int size: 2
        property bool values_ready: true
        property string error: ""
        property var searches: []

        function top(query: string, limit: int): var {
            fakeOptions.searches.push(query);
            return fakeOptions.like("top", {
                rows: [],
                total: 0,
                any_word: false
            });
        }

        of: "OptionModel"
        helpers: ["searches"]
    }

    ListModel {
        id: fakeTree

        property FakeModel recorded: FakeModel {
            of: "OptionModel"
            fake: fakeTree
        }
        property bool all_open: false
        property int size: 2
        property int total: 2
        property bool any_word: false
        property bool tree_building: false

        function open_tree(): void {
        }
    }

    FakeApp {
        id: fakeApp

        optionModel: fakeOptions
        treeModel: fakeTree
        homeTreeModel: fakeTree

        homeModel: FakeModel {
            property int size: 0

            of: "OptionModel"
        }
        systemModel: FakeModel {
            id: fakeSystem

            property var home_users: like("home_users", [])
            property string home_user: ""
            property bool running: false
            property string target_error: ""
            property string home_state: "available"
            property bool busy: false

            of: "SystemModel"
        }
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

        function test_aHostWithoutHomeManagerLeadsToItsList(): void {
            fakeApp.section = "hometree";
            createTemporaryObject(pageComponent, root, {
                home: true
            });
            wait(0);
            compare(fakeApp.section, "hometree");

            fakeApp.section = "overview";
            fakeSystem.home_state = "none";
            wait(0);
            compare(fakeApp.section, "overview");

            fakeApp.section = "hometree";
            compare(fakeApp.section, "hometree");
            tryCompare(fakeApp, "section", "home");
        }

        name: "TreePage"
        when: windowShown
    }
}
