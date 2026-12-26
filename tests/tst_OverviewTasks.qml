import QtQuick
import QtTest

import "../src/qml/pages/overview/results.js" as Results
import "../src/qml/pages/overview/tasks.js" as Tasks

Item {
    id: root

    width: 200
    height: 200

    FakeApp {
        id: fakeApp

        systemModel: FakeModel {
            property string kind: "nixos"

            of: "SystemModel"
        }
        optionModel: FakeOptions {
        }
        homeModel: FakeOptions {
        }
        recipesModel: FakeModel {
            property var list: null

            of: "RecipesModel"
        }
    }

    TestCase {
        function hit(target: string, title: string): var {
            return {
                kind: "option",
                target: target,
                label: target.replace("home.alice.", ""),
                title: title,
                words: ["night", "light"]
            };
        }

        function init(): void {
            fakeApp.hasHomeManager = true;
            fakeApp.homeModel.size = 1;
            fakeApp.optionModel.hits_by_intent = [hit("services.redshift.enable", "Warm screen")];
            fakeApp.homeModel.hits_by_intent = [hit("home.alice.services.gammastep.enable", "Warm screen")];
            fakeApp.optionModel.some_words = false;
        }

        function test_theHitsOfTheSystemComeBeforeThoseOfTheHome(): void {
            const items = Tasks.group(fakeApp, "night light", false).items;
            compare(items.map(item => item.title), ["services.redshift.enable", "services.gammastep.enable"]);
            compare(items.map(item => item.open.home), [false, true]);
            compare(items[0].subtitle, "Warm screen · found by night, light");
            compare(items.map(item => item.tag), ["NixOS", "Home Manager"]);
        }

        function test_theHomeIsLeftOutWithoutHomeManager(): void {
            fakeApp.hasHomeManager = false;
            compare(Tasks.group(fakeApp, "night light", false).items.length, 1);
        }

        function test_atMostThreeHitsAndNoRecipe(): void {
            const recipe = {
                kind: "recipe",
                target: "night-light",
                label: "",
                title: "Make the screen warmer",
                words: ["night"]
            };
            fakeApp.optionModel.hits_by_intent = [recipe, hit("a", "A")];
            fakeApp.homeModel.hits_by_intent = [recipe, hit("b", "B"), hit("c", "C")];
            const items = Tasks.group(fakeApp, "night", false).items;
            compare(items.map(item => item.title), ["a", "b", "c"]);
        }

        function test_aNameWithADotIsOneLineUntilItIsUnfolded(): void {
            const rows = Results.rows([Tasks.group(fakeApp, "services.redshift", false)]);
            compare(rows.length, 1);
            verify(Results.selectable(rows[0]));
            compare(rows[0].group.more, "Show 2 Hits by Task");
            compare(Results.targetOf(rows[0]).kind, "unfold");
            compare(Results.rows([Tasks.group(fakeApp, "services.redshift", true)]).length, 3);
        }

        function test_noHitsShowNoLine(): void {
            fakeApp.optionModel.hits_by_intent = [];
            fakeApp.homeModel.hits_by_intent = [];
            compare(Results.rows([Tasks.group(fakeApp, "a.b", false), Tasks.group(fakeApp, "a", false)]).length, 0);
        }

        function test_theHeadingSaysWhenOnlySomeWordsMatch(): void {
            const heading = () => Results.optionGroup("options", "NixOS Options", "All %1", fakeApp.optionModel, "q", "option", name => name).title;
            compare(heading(), "NixOS Options");
            fakeApp.optionModel.some_words = true;
            compare(heading(), "NixOS Options · Some Words Match");
        }

        name: "OverviewTasks"
        when: windowShown
    }
}
