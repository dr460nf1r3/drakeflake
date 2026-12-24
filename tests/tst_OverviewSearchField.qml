import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages/overview"

Item {
    id: root

    property var none: ({
            rows: [],
            total: 0
        })
    property int found: 1

    width: 800
    height: 600

    QtObject {
        id: fakeApp

        readonly property bool macos: false
        readonly property bool hasHomeManager: false
        readonly property QtObject optionModel: FakeOptions {
            function top(query: string, count: int): var {
                return root.found === 0 ? root.none : {
                    rows: [
                        {
                            name: "services.alpha",
                            summary: "",
                            value: ""
                        }
                    ],
                    total: root.found
                };
            }
        }
        readonly property QtObject configuredModel: FakeOptions {
        }
        readonly property QtObject homeModel: FakeOptions {
        }
        readonly property QtObject functionModel: FakeOptions {
            property string state: "loading"
        }
        readonly property QtObject packageModel: FakeOptions {
            property var overview_commands: ({
                    command: "",
                    attrs: []
                })

            signal state_changed

            function find_overview_command(query: string): void {
            }
        }
        readonly property QtObject searchModel: QtObject {
            property var flake_hits: ({
                    query: "",
                    hits: [],
                    total: 0
                })

            signal state_changed

            function search_flake(query: string): void {
            }
        }
        readonly property QtObject inputsModel: QtObject {
            property var inputs: []
        }
        readonly property QtObject generationsModel: QtObject {
            property var generations: []
            property var history: []
        }
        readonly property QtObject systemModel: QtObject {
            property string kind: "nixos"
            property string home_user: ""
            property var capabilities: ({
                    generations: true,
                    images: true,
                    rebuild: []
                })
        }
    }

    Component {
        id: searchComponent

        OverviewSearch {
            width: 600
            app: fakeApp
        }
    }

    TestCase {
        property var search: null

        function init(): void {
            root.found = 1;
            fakeApp.searchModel.flake_hits = {
                query: "",
                hits: [],
                total: 0
            };
            search = createTemporaryObject(searchComponent, root);
            search.focusSearch();
        }

        function lateHits(): void {
            fakeApp.searchModel.flake_hits = {
                query: "zz9",
                total: 1,
                hits: [
                    {
                        file: "/f/a.nix",
                        display: "a.nix",
                        line: 1,
                        kind: "value",
                        path: "",
                        snippet: "zz9"
                    }
                ]
            };
            fakeApp.searchModel.state_changed();
        }

        function test_lateResultsDoNotReopenAClosedList(): void {
            search.searchFor("zz9");
            verify(search.popup.visible);
            keyClick(Qt.Key_Escape);
            tryVerify(() => !search.popup.visible);
            const before = search.rows.length;
            lateHits();
            verify(search.rows.length > before);
            verify(!search.popup.visible);
        }

        function test_lateResultsOpenAListThatHadNone(): void {
            root.found = 0;
            search.searchFor("zz9");
            verify(!search.popup.visible);
            lateHits();
            verify(search.popup.visible);
        }

        function test_anArrowShowsTheListBeforeItMoves(): void {
            search.searchFor("zz9");
            keyClick(Qt.Key_Escape);
            tryVerify(() => !search.popup.visible);
            const current = search.current;
            keyClick(Qt.Key_Down);
            verify(search.popup.visible);
            compare(search.current, current);
        }

        name: "OverviewSearchField"
        when: windowShown
    }

    component FakeOptions: QtObject {
        property int size: 0

        function top(query: string, count: int): var {
            return root.none;
        }
    }
}
