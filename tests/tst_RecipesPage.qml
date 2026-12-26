import QtQuick
import QtTest

import "../src/qml/pages"
import "../src/qml/pages/overview/results.js" as Search

Item {
    id: root

    width: 800
    height: 600

    QtObject {
        id: fakeStack

        property int currentIndex: 0
        property int depth: 1
        property var items: []

        function push(page: var): void {
            fakeStack.items = [page];
        }

        function pop(): void {
        }
    }

    FakeApp {
        id: fakeApp

        pageStack: fakeStack
        pageParent: root

        recipesModel: FakeModel {
            id: fakeModel

            property var list: null
            property var current: null
            property string error: ""
            property bool looking: false
            property var opened: []

            function open(id: string): void {
                fakeModel.opened = fakeModel.opened.concat([id]);
            }

            function close(): void {
            }

            of: "RecipesModel"
            helpers: ["opened"]
        }
        changeModel: FakeModel {
            property int count: 0
            property bool ready: true

            of: "ChangeModel"
        }
        systemModel: FakeModel {
            property string kind: "nixos"
            property bool running: false
            property string target_error: ""

            of: "SystemModel"
        }
    }

    Component {
        id: pageComponent

        RecipesPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        id: testCase

        property var page: null

        function recipes(): var {
            return fakeModel.like("list", [
                {
                    id: "steam",
                    category: "gaming",
                    title: "Play my Steam games",
                    keywords: "proton",
                    missing: null
                },
                {
                    id: "battery",
                    category: "laptop",
                    title: "Make my laptop battery last longer",
                    summary: "Saves power",
                    keywords: "tlp",
                    missing: {
                        kind: "option",
                        name: "services.<b>tlp</b>.enable"
                    },
                    used: true
                }
            ]);
        }

        function init(): void {
            fakeModel.opened = [];
            fakeModel.list = testCase.recipes();
            fakeApp.systemModel.kind = "nixos";
            testCase.page = createTemporaryObject(pageComponent, root);
        }

        function cleanup(): void {
            for (const opened of fakeStack.items)
                opened.destroy();
            fakeStack.items = [];
        }

        function test_theListHasEveryRecipe(): void {
            tryVerify(() => findChild(testCase.page, "recipe_battery") !== null);
            compare(findChild(testCase.page, "recipeList").count, 2);
            compare(findChild(testCase.page, "recipePlaceholder").visible, false);
        }

        function test_aRecipeThatDoesNotWorkSaysWhyAsPlainText(): void {
            tryVerify(() => findChild(testCase.page, "recipe_battery") !== null);
            const details = findChild(findChild(testCase.page, "recipe_battery"), "recipeDetails");
            verify(details.text.includes("services.<b>tlp</b>.enable"));
            compare(details.textFormat, Text.PlainText);
        }

        function test_theSearchReadsTitlesAndKeywords_data(): var {
            return [
                {
                    query: "Games",
                    found: ["steam"]
                },
                {
                    query: "tlp",
                    found: ["battery"]
                },
                {
                    query: "laptop power",
                    found: ["battery"]
                },
                {
                    query: "printer",
                    found: []
                }
            ];
        }

        function test_theSearchReadsTitlesAndKeywords(data: var): void {
            const field = findChild(testCase.page, "recipeSearch");
            field.text = data.query;
            field.accepted();
            compare(testCase.page.shown.map(recipe => recipe.id), data.found);
            compare(findChild(testCase.page, "recipePlaceholder").visible, data.found.length === 0);
        }

        function test_aClickOpensTheRecipe(): void {
            tryVerify(() => findChild(testCase.page, "recipe_steam") !== null);
            findChild(testCase.page, "recipe_steam").clicked();
            tryCompare(fakeModel, "opened", ["steam"]);
            compare(fakeStack.items.length, 1);
        }

        function test_nothingIsListedBeforeTheOptionsAreThere(): void {
            fakeModel.list = null;
            compare(findChild(testCase.page, "recipePlaceholder").text, "Loading options…");
            fakeApp.systemModel.kind = "darwin";
            compare(findChild(testCase.page, "recipePlaceholder").text, "No recipes for nix-darwin yet");
        }

        function test_theOverviewFindsOnlyWhatWorks(): void {
            compare(Search.recipeGroup(fakeApp, "steam").items.map(item => item.open.id), ["steam"]);
            compare(Search.recipeGroup(fakeApp, "battery")?.items.length ?? 0, 0);
        }

        name: "RecipesPage"
        when: windowShown
    }
}
