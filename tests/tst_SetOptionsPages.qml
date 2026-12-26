import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    width: 800
    height: 600

    ListModel {
        id: options

        property FakeModel recorded: FakeModel {
            of: "OptionModel"
            fake: options
        }
        property int total: 240
        property int size: 0
        property bool has_more: false
        property bool values_ready: true
        property bool any_word: false
        property int revision: 0
        property string values_error: ""
        property string error: ""

        signal state_changed

        function search(query: string): void {
        }

        function related(query: string, count: int): var {
            return [];
        }

        function namespaces(): var {
            return [];
        }
    }

    FakeApp {
        id: fakeApp

        property string configuredQuery: ""
        property string homeQuery: ""
        property string homeNamespace: ""
        property bool homeOnlyUser: false
        property bool homeShowTemplated: false

        configuredModel: options
        homeModel: options

        systemModel: FakeModel {
            property bool busy: false
            property bool running: false
            property string host: "alpha"
            property string target_error: ""
            property var home_users: like("home_users", ["alice"])
            property string home_user: "alice"
            property string home_state: "available"
            property string home_error: ""

            of: "SystemModel"
        }
    }

    Component {
        id: configuredPage

        ConfiguredPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    Component {
        id: homePage

        HomeManagerPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        function test_theCountNamesWhatItCounts_data(): var {
            return [
                {
                    tag: "all",
                    query: "",
                    total: 240,
                    text: "240 options set by your configuration on alpha"
                },
                {
                    tag: "one",
                    query: "",
                    total: 1,
                    text: "1 option set by your configuration on alpha"
                },
                {
                    tag: "found",
                    query: "ssh",
                    total: 4,
                    text: "4 matching options"
                }
            ];
        }

        function test_theCountNamesWhatItCounts(data: var): void {
            const page = createTemporaryObject(configuredPage, root);
            options.total = data.total;
            fakeApp.configuredQuery = data.query;
            compare(findChild(page, "configuredCount").text, data.text);
            fakeApp.configuredQuery = "";
        }

        function test_aFailedHomeManagerReadShowsItsReason(): void {
            options.values_ready = false;
            const page = createTemporaryObject(homePage, root);
            const placeholder = findChild(page, "homePlaceholder");
            verify(placeholder.busy);
            options.error = "no <b>module</b>";
            verify(!placeholder.busy);
            verify(placeholder.explanation.includes("&lt;b&gt;"));
            options.error = "";
            options.values_ready = true;
        }

        name: "SetOptionsPages"
        when: windowShown
    }
}
