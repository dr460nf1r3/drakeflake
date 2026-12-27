import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages/overview"

Item {
    id: root

    property int found: 1

    width: 800
    height: 600

    FakeApp {
        id: fakeApp

        optionModel: FakeOptions {
            hits: root.found
            rows: [
                {
                    name: "services.alpha"
                }
            ]
        }
        configuredModel: FakeTop {
        }
        homeModel: FakeOptions {
        }
        functionModel: FakeTop {
            property string state: "loading"

            of: "FunctionModel"
        }
        packageModel: FakeTop {
            property var overview_commands: ({
                    command: "",
                    attrs: []
                })

            signal state_changed

            function find_overview_command(query: string): void {
            }

            of: "PackageModel"
        }
        searchModel: FakeModel {
            property var flake_hits: like("flake_hits", {
                query: "",
                hits: [],
                total: 0
            })

            signal state_changed

            function search_flake(query: string): void {
            }

            of: "SearchModel"
        }
        inputsModel: FakeModel {
            property var inputs: []

            of: "InputsModel"
        }
        recipesModel: FakeModel {
            property var list: null

            of: "RecipesModel"
        }
        generationsModel: FakeModel {
            property var generations: []
            property var history: []

            of: "GenerationsModel"
        }
        systemModel: FakeModel {
            property string kind: "nixos"
            property string home_user: ""
            property var capabilities: like("capabilities", {
                generations: true,
                images: true,
                rebuild: []
            })

            of: "SystemModel"
        }
    }

    Component {
        id: searchComponent

        OverviewSearch {
            width: 600
            app: fakeApp
        }
    }

    // The window has one like it.
    Component {
        id: escapeComponent

        Shortcut {
            property int count: 0

            sequence: "Escape"

            onActivated: count += 1
        }
    }

    TestCase {
        property var search: null
        property QtObject recipesPage: QtObject {
            property var opened: []

            function show(id: string): void {
                opened = opened.concat([id]);
            }
        }

        function init(): void {
            root.found = 1;
            fakeApp.optionModel.hits_by_intent = [];
            fakeApp.shown = [];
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

        function test_escapeClosesTheListAndNotThePage(): void {
            const shortcut = createTemporaryObject(escapeComponent, root);
            search.searchFor("zz9");
            keyClick(Qt.Key_Escape);
            tryVerify(() => !search.popup.visible);
            compare(shortcut.count, 0);
            keyClick(Qt.Key_Escape);
            compare(shortcut.count, 1);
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

        function test_aHitByTaskOpensItsOption(): void {
            fakeApp.optionModel.hits_by_intent = [
                {
                    kind: "option",
                    target: "services.tlp.enable",
                    label: "services.tlp.enable",
                    title: "Make the battery last longer",
                    words: ["battery"]
                }
            ];
            search.searchFor("battery");
            compare(search.rows[0].group.key, "tasks");
            keyClick(Qt.Key_Return);
            compare(fakeApp.shownOf("option"), ["services.tlp.enable"]);

            search.searchFor("services.tlp");
            verify(search.rows[0].group.more.length > 0);
            search.move(-1);
            compare(search.current, 0);
            keyClick(Qt.Key_Return);
            compare(search.rows[1].item.title, "services.tlp.enable");
            compare(search.current, 1);
            verify(search.popup.visible);
        }

        function test_aRecipeIsListedOnceAndOpensItsPage(): void {
            fakeApp.sectionPages = {
                recipes: recipesPage
            };
            fakeApp.recipesModel.list = fakeApp.recipesModel.like("list", [
                {
                    id: "steam",
                    category: "gaming",
                    title: "Play my Steam games",
                    keywords: "games",
                    missing: null
                }
            ]);
            fakeApp.optionModel.hits_by_intent = [
                {
                    kind: "recipe",
                    target: "steam",
                    label: "",
                    title: "Play my Steam games",
                    words: ["games"]
                }
            ];
            search.searchFor("games");
            compare(search.rows.map(row => row.header ? row.group.key : row.item.title).slice(0, 2), ["recipes", "Play my Steam games"]);
            compare(search.rows.filter(row => row.item?.title === "Play my Steam games").length, 1);
            keyClick(Qt.Key_Return);
            compare(fakeApp.section, "recipes");
            compare(recipesPage.opened, ["steam"]);
            compare(fakeApp.shownOf("option"), []);
        }

        function test_theOtherRecipesUnfoldUntilTheQueryChanges(): void {
            fakeApp.recipesModel.list = fakeApp.recipesModel.like("list", [1, 2, 3, 4, 5].map(number => ({
                        id: "game" + number,
                        category: "gaming",
                        title: "Play game " + number,
                        keywords: "games",
                        missing: null
                    })));
            const shown = () => search.groups.find(group => group.key === "recipes").items.length;
            search.searchFor("play");
            compare(shown(), 3);
            keyClick(Qt.Key_Up);
            keyClick(Qt.Key_Return);
            compare(shown(), 5);
            verify(search.popup.visible);
            search.searchFor("game");
            compare(shown(), 3);
        }

        name: "OverviewSearchField"
        when: windowShown
    }
}
