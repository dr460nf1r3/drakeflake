import QtQuick
import QtTest

import "../src/qml/pages"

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

        // Eight categories with ten recipes each. The third of a category lacks an option.
        function many(change: var): var {
            const list = [];

            for (let i = 0; i < 80; i++) {
                const category = "kind-" + i % 8;
                list.push(Object.assign({
                    id: "made" + i,
                    category: category,
                    title: "Recipe " + String(i).padStart(2, "0"),
                    summary: "Sets up something that takes more than one line of text on a narrow page",
                    keywords: "",
                    missing: Math.floor(i / 8) === 2 ? {
                        kind: "option",
                        name: "a.b"
                    } : null,
                    used: false,
                    saved: false
                }, change?.(i) ?? {}));
            }

            return fakeModel.like("list", list);
        }

        function isVisible(id: string): bool {
            const row = findChild(testCase.page, "recipe_" + id);
            const list = findChild(testCase.page, "recipeList");
            return row !== null && row.y >= list.contentY && row.y + row.height <= list.contentY + list.height;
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

        function test_everyCategoryHasAHeading(): void {
            const list = findChild(testCase.page, "recipeList");
            const headings = () => list.contentItem.children.filter(item => item.objectName === "recipeSection").map(item => item.text);

            tryVerify(() => headings().length === 2);
            compare(headings().sort(), ["Gaming", "Laptop"]);
        }

        function test_theListHasEveryRecipe(): void {
            tryVerify(() => findChild(testCase.page, "recipe_battery") !== null);
            compare(findChild(testCase.page, "recipeList").count, 2);
            compare(findChild(testCase.page, "recipePlaceholder").visible, false);
        }

        function test_aRecipeThatDoesNotWorkSaysWhyAsPlainText(): void {
            tryVerify(() => findChild(testCase.page, "recipe_battery") !== null);
            const details = findChild(findChild(testCase.page, "recipe_battery"), "recipeDetails");
            tryVerify(() => details.text.includes("services.<b>tlp</b>.enable"));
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
            tryCompare(findChild(testCase.page, "recipePlaceholder"), "visible", data.found.length === 0);
        }

        function test_aClickOpensTheRecipe(): void {
            tryVerify(() => findChild(testCase.page, "recipe_steam") !== null);
            findChild(testCase.page, "recipe_steam").clicked();
            tryCompare(fakeModel, "opened", ["steam"]);
            compare(fakeStack.items.length, 1);
            verify(findChild(testCase.page, "recipe_steam").background.selected);
            verify(!findChild(testCase.page, "recipe_battery").background.selected);
        }

        function test_aLongListIsGroupedWithTheUsableRecipesFirst(): void {
            fakeModel.list = testCase.many();
            const list = findChild(testCase.page, "recipeList");
            compare(list.count, 80);
            compare(testCase.page.shown.slice(0, 10).map(recipe => recipe.category), Array(10).fill("kind-0"));
            compare(testCase.page.shown[9].id, "made16");
            compare(testCase.page.shown[10].id, "made1");
            tryVerify(() => list.itemAtIndex(0) !== null);
            compare(list.itemAtIndex(0).ListView.section, "kind-0");
            verify(list.itemAtIndex(0).y > list.originY, "no heading above the first row");
            verify(list.itemAtIndex(40) === null, "every row is built at once");
        }

        function test_aCategoryLeavesTheOthersOut(): void {
            fakeModel.list = testCase.many();
            const picker = findChild(testCase.page, "recipeCategory");
            compare(picker.options.length, 9);
            compare(picker.options[1].label, "Kind 0");
            picker.picked("kind-3");
            compare(findChild(testCase.page, "recipeList").count, 10);

            fakeModel.list = testCase.recipes();
            compare(picker.currentValue, "");
            compare(findChild(testCase.page, "recipeList").count, 2);
        }

        function test_theOpenRecipeStaysMarkedAndInView(): void {
            fakeModel.list = testCase.many();
            testCase.page.show("made71");
            const list = findChild(testCase.page, "recipeList");
            tryVerify(() => testCase.isVisible("made71"));
            verify(list.currentItem.background.selected);

            testCase.page.width = 300;
            tryVerify(() => testCase.isVisible("made71"));

            const before = list.contentY;
            fakeModel.list = testCase.many(i => ({
                        used: i === 71
                    }));
            compare(list.contentY, before);
            tryVerify(() => findChild(list.currentItem, "recipeTag").visible);

            fakeModel.list = null;
            compare(list.count, 0);
            fakeModel.list = testCase.many();
            tryVerify(() => testCase.isVisible("made71"));
            compare(list.currentItem.recipeId, "made71");
        }

        function test_aReloadKeepsThePlaceWithoutAnOpenRecipe(): void {
            fakeModel.list = testCase.many();
            const list = findChild(testCase.page, "recipeList");
            list.positionViewAtIndex(40, ListView.Beginning);
            const first = list.indexAt(0, list.contentY + 60);
            fakeModel.list = null;
            fakeModel.list = testCase.many();
            tryVerify(() => Math.abs(list.indexAt(0, list.contentY + 60) - first) <= 1);
        }

        function test_theTagTellsStagedFromSaved_data(): var {
            return [
                {
                    tag: "untouched",
                    used: false,
                    saved: false,
                    text: ""
                },
                {
                    tag: "staged",
                    used: true,
                    saved: false,
                    text: "staged"
                },
                {
                    tag: "saved",
                    used: true,
                    saved: true,
                    text: "set up"
                }
            ];
        }

        function test_theTagTellsStagedFromSaved(data: var): void {
            fakeModel.list = testCase.many(() => ({
                        used: data.used,
                        saved: data.saved
                    }));
            tryVerify(() => findChild(testCase.page, "recipe_made0") !== null);
            const tag = findChild(findChild(testCase.page, "recipe_made0"), "recipeTag");
            tryCompare(tag, "visible", data.text !== "");
            if (tag.visible)
                compare(tag.text, data.text);
        }

        function test_nothingIsListedBeforeTheOptionsAreThere(): void {
            fakeModel.list = null;
            compare(findChild(testCase.page, "recipePlaceholder").text, "Loading options…");

            fakeModel.list = [];
            compare(findChild(testCase.page, "recipePlaceholder").text, "No matching recipe");

            fakeApp.systemModel.kind = "darwin";
            compare(findChild(testCase.page, "recipePlaceholder").text, "No recipes for nix-darwin yet");
        }

        name: "RecipesPage"
        when: windowShown
    }
}
