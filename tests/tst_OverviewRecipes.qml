import QtQuick
import QtTest

import "../src/qml/pages/overview/results.js" as Results

Item {
    id: root

    width: 200
    height: 200

    FakeApp {
        id: fakeApp

        optionModel: FakeOptions {
        }
        recipesModel: FakeModel {
            property var list: null

            of: "RecipesModel"
        }
    }

    TestCase {
        function recipe(id: string, title: string, summary: string, keywords: string, category: string): var {
            return {
                id: id,
                category: category,
                title: title,
                summary: summary,
                keywords: keywords,
                missing: null
            };
        }

        function init(): void {
            fakeApp.optionModel.hits_by_intent = [];
            fakeApp.recipesModel.list = fakeApp.recipesModel.like("list", [recipe("steam", "Play my Steam games", "Installs Steam with what it needs for games made for Linux and for Windows.", "steam proton games gaming valve", "gaming"), recipe("battery", "Make my laptop battery last longer", "Turns on one tool that saves power, and can stop charging early to protect the battery.", "battery power energy tlp charge threshold laptop powersave", "laptop"), recipe("flathub", "Install apps from Flathub", "Turns on Flatpak, which runs apps from Flathub next to those of nixpkgs.", "flatpak flathub store apps sandbox", "apps")]);
        }

        function found(query: string): var {
            return Results.recipeGroup(fakeApp, query).items.map(item => item.open.id);
        }

        function test_whatFindsARecipe_data(): var {
            return [
                {
                    tag: "title",
                    query: "Steam games",
                    ids: ["steam"]
                },
                {
                    tag: "summary",
                    query: "protect",
                    ids: ["battery"]
                },
                {
                    tag: "keyword",
                    query: "sandbox",
                    ids: ["flathub"]
                },
                {
                    tag: "parts of words in any order",
                    query: " lap  BATT ",
                    ids: ["battery"]
                },
                {
                    tag: "every word counts",
                    query: "steam battery",
                    ids: []
                },
                {
                    tag: "the title before the summary",
                    query: "install",
                    ids: ["flathub", "steam"]
                }
            ];
        }

        function test_whatFindsARecipe(data: var): void {
            compare(found(data.query), data.ids);
        }

        function test_aHitShowsWhatTheRecipeIsFor(): void {
            const item = Results.recipeGroup(fakeApp, "steam").items[0];
            compare(item.title, "Play my Steam games");
            verify(item.subtitle.startsWith("Installs Steam"));
            verify(item.icon.length > 0);
        }

        function test_aRecipeThatDoesNotWorkSaysWhy(): void {
            const list = fakeApp.recipesModel.list;
            list[0].missing = {
                kind: "option",
                name: "programs.steam.enable"
            };
            fakeApp.recipesModel.list = list;
            fakeApp.optionModel.hits_by_intent = [intent("steam")];
            compare(found("steam"), ["steam"]);
            verify(Results.recipeGroup(fakeApp, "steam").items[0].subtitle.includes("programs.steam.enable"));
            const all = found("a");
            compare(all[all.length - 1], "steam");
        }

        function intent(id: string): var {
            return {
                kind: "recipe",
                target: id,
                label: "",
                title: id,
                words: ["charging"]
            };
        }

        function test_aSentenceFindsARecipeByItsMeaning(): void {
            fakeApp.optionModel.hits_by_intent = [intent("battery")];
            compare(found("my notebook runs out of power"), ["battery"]);
            compare(found("services.tlp"), []);
        }

        name: "OverviewRecipes"
        when: windowShown
    }
}
