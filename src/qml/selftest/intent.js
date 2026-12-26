.pragma library

const goal = "make my laptop battery last longer";

function steps(test) {
    const page = () => test.app.pageStack.items[0];
    const overview = () => page().search;
    const options = () => test.app.optionModel;
    const group = key => overview().groups.find(group => group.key === key);
    const tasks = () => group("tasks");
    const recipes = () => group("recipes")?.items ?? [];
    const hit = () => test.findChild(page(), "relatedHit");
    const count = () => test.findChild(page().header, "optionsCount").text;
    const noHome = () => test.app.systemModel.home_users.length === 0;
    const search = query => {
        test.app.optionQuery = query;
        options().search(query);
    };

    return [
        {
            name: "intent: a goal on the overview",
            run: () => {
                test.app.showSection("overview");
                overview().searchFor(goal);
            },
            until: () => overview().rows.length > 0,
            then: () => {
                test.check(overview().rows[0].group.key === "recipes", "the first group is " + overview().rows[0].group.key);
                test.check(recipes()[0]?.open.id === "battery", "the first recipe is " + JSON.stringify(recipes()));
                test.check(tasks().items[0].title === "services.power-profiles-daemon.enable", "the first hit is " + tasks().items[0].title);
                test.check(tasks().items[0].subtitle.includes("battery, last, longer"), "the hit gives no reason: " + tasks().items[0].subtitle);
                test.check(tasks().items.length <= 3, tasks().items.length + " hits by task");
                test.check(!tasks().items.some(item => item.open.hit.kind === "recipe"), "a recipe is listed twice");
            },
            delay: 800
        },
        {
            name: "screenshot intent overview",
            run: () => test.shot("01e-intent-overview"),
            delay: 800
        },
        {
            name: "intent: the hit opens its option",
            run: () => overview().open(tasks().items[0].open),
            until: () => test.app.pageStack.currentItem.optionName === "services.power-profiles-daemon.enable",
            then: () => test.check(test.app.changeModel.option_state("services.power-profiles-daemon.enable") === "", "a hit staged its option"),
            delay: 500
        },
        {
            name: "intent: parts of words find a recipe on the overview",
            run: () => {
                test.app.showSection("overview");
                overview().searchFor("gam stea");
            },
            until: () => recipes().length > 0,
            then: () => test.check(recipes()[0].open.id === "steam" && recipes()[0].title === "Play my Steam games", "found " + JSON.stringify(recipes())),
            delay: 800
        },
        {
            name: "intent: the recipe of the overview opens",
            run: () => {
                test.shot("01f-overview-recipe");
                overview().open(recipes()[0].open);
            },
            until: () => test.app.section === "recipes" && test.app.pageStack.currentItem.recipe === "steam" && test.app.recipesModel.current?.id === "steam",
            delay: 500
        },
        {
            name: "intent: a goal on the options page",
            run: () => {
                test.app.showSection("options");
                search("battery");
            },
            until: () => hit() !== null && hit().visible,
            then: () => {
                test.check(options().total > 0 && !options().any_word, "battery has no exact match");
                test.check(!count().includes("Nothing matches"), "the count says " + count());
            },
            delay: 800
        },
        {
            name: "screenshot intent options",
            run: () => test.shot("02b-intent-options"),
            delay: 800
        },
        {
            name: "intent: a goal finds its recipe",
            run: () => search("play steam games"),
            until: () => hit()?.modelData.target === "steam",
            then: () => test.check(hit().contentItem.children[0].text === "Play my Steam games", "the recipe is shown as " + hit().contentItem.children[0].text),
            delay: 800
        },
        {
            name: "screenshot intent recipe",
            run: () => test.shot("02b-intent-recipe"),
            delay: 800
        },
        {
            name: "intent: the hit opens the recipe",
            run: () => hit().clicked(),
            until: () => test.app.section === "recipes" && test.app.pageStack.currentItem.recipe === "steam" && test.app.recipesModel.current?.id === "steam",
            then: () => test.app.showSection("options"),
            delay: 500
        },
        {
            name: "intent: a part of an option name is searched as before",
            run: () => search("services.openssh"),
            delay: 500
        },
        {
            name: "intent: no hits for an option name",
            run: () => {
                test.check(!options().any_word && options().top("services.openssh", 1).rows[0].name.startsWith("services.openssh"), "services.openssh finds something else");
                test.check(hit() === null, "hits by task for services.openssh");
            }
        },
        {
            name: "intent: a name with a dot folds the hits",
            run: () => search("services.printing"),
            until: () => test.findChild(page(), "unfoldRelated")?.visible === true,
            then: () => {
                test.check(hit() === null, "the hits are not folded");
                test.shot("02c-intent-folded");
            },
            delay: 800
        },
        {
            name: "intent: unfolded",
            run: () => test.findChild(page(), "unfoldRelated").clicked(),
            until: () => hit() !== null
        },
        {
            name: "intent: some of the words are enough",
            run: () => search("printer my sister bought"),
            until: () => options().any_word,
            then: () => {
                test.check(options().total > 0, "nothing found with some of the words");
                test.check(count().includes("Nothing matches every word"), "the count says " + count());
                test.check(options().top("printer my sister bought", 3).any_word, "the overview does not say that only some words match");
            },
            delay: 800
        },
        {
            name: "screenshot intent some words",
            run: () => test.shot("02d-intent-some-words"),
            delay: 800
        },
        {
            name: "intent: words without any meaning",
            run: () => search("zzqx qqzx"),
            until: () => options().total === 0 && test.findChild(page(), "optionsPlaceholder")?.visible === true,
            then: () => {
                test.check(!options().any_word, "nonsense matches some words");
                search("");
            }
        },
        {
            name: "intent: a goal on the home manager page",
            skip: noHome,
            run: () => {
                test.app.showSection("home");
                test.app.homeQuery = "blue light";
                test.app.homeModel.search("blue light");
            },
            timeout: 600000,
            until: () => test.app.homeModel.size > 0 && hit() !== null,
            then: () => test.check(hit().modelData.label === "services.gammastep.enable", "the first hit is " + hit().modelData.label),
            delay: 800
        },
        {
            name: "screenshot intent home manager",
            skip: noHome,
            run: () => test.shot("09c-intent-home"),
            delay: 800
        },
        {
            name: "intent: searches cleared",
            run: () => {
                test.app.homeQuery = "";
                test.app.homeModel.search("");
                test.app.showSection("overview");
                overview().searchFor("");
            },
            delay: 500
        }
    ];
}
