.pragma library
.import "../pages/overview/results.js" as Results

const PROFILES = "services.power-profiles-daemon.enable";
const TLP = "services.tlp.enable";
const LIMIT = "services.tlp.settings.STOP_CHARGE_THRESH_BAT0";

function recipes(test) {
    return test.app.recipesModel;
}

function changes(test) {
    return test.app.changeModel;
}

function page(test) {
    return test.app.pageStack.currentItem;
}

function action(test, name) {
    return page(test).actions.find(action => action.objectName === name);
}

function answer(test, question, value) {
    test.findChild(test.findChild(page(test), "question_" + question), "answerPicker").picked(value);
}

function turnOn(test, question) {
    const toggle = test.findChild(test.findChild(page(test), "question_" + question), "answerSwitch");
    toggle.toggle();
    toggle.toggled();
}

function row(test, option) {
    return recipes(test).current.rows.find(row => row.name === option);
}

// The present values of the open recipe are read.
function isRead(test, id) {
    return recipes(test).error !== "" || recipes(test).current?.id === id && recipes(test).current.known && !recipes(test).looking;
}

function steps(test) {
    return [].concat(steam(test), battery(test));
}

function steam(test) {
    const notice = () => test.findChild(page(test), "recipeUnfree");
    const dialog = () => test.findChild(page(test), "recipeNotices").dialog;

    return [
        {
            name: "the recipes are listed",
            run: () => {
                test.stagedBefore = changes(test).count;
                test.app.showSection("recipes");
            },
            timeout: 300000,
            until: () => test.findChild(page(test), "recipe_steam") !== null,
            then: () => {
                const broken = recipes(test).list.filter(recipe => ["option", "package"].includes(recipe.missing?.kind));
                test.check(broken.length === 0, "recipes: " + JSON.stringify(broken));
                const found = Results.recipeGroup(test.app, "proton");
                test.check(found.items.some(item => item.open.id === "steam"), "the overview does not find the recipe");
            },
            delay: 600
        },
        {
            name: "screenshot recipes",
            run: () => test.shot("09w-recipes")
        },
        {
            name: "a category leaves the other recipes out",
            run: () => test.findChild(page(test), "recipeCategory").picked("gaming"),
            delay: 400,
            then: () => {
                test.check(page(test).shown.length > 0 && page(test).shown.every(recipe => recipe.category === "gaming"), "other categories are listed");
                test.findChild(page(test), "recipeCategory").picked("");
            }
        },
        {
            name: "a recipe says that it needs an unfree package",
            run: () => test.findChild(page(test), "recipe_steam").clicked(),
            timeout: 300000,
            until: () => isRead(test, "steam") && notice() !== null,
            then: () => {
                test.check(recipes(test).error === "", "steam: " + recipes(test).error);
                test.check(!action(test, "recipeStage").enabled, "a build that would fail can be staged");
                turnOn(test, "remote-play");
                notice().actions[0].trigger();
            },
            delay: 800
        },
        {
            name: "the package is allowed and the recipe staged",
            run: () => dialog().stage(),
            until: () => action(test, "recipeStage").enabled,
            then: () => action(test, "recipeStage").trigger()
        },
        {
            name: "a staged recipe has nothing left to do",
            until: () => recipes(test).current.done && recipes(test).current.used,
            then: () => {
                const text = changes(test).preview();
                test.check(changes(test).setting("programs.steam.remotePlay.openFirewall", "").input === "true", "the answer is not staged:\n" + text);
                test.check(changes(test).setting("programs.steam.enable", "").input === "true", "Steam is not staged");
                test.check(!text.includes("dedicatedServer"), "a question answered with no was staged:\n" + text);

                const tick = test.findChild(test.findChild(page(test), "step_sign-in"), "stepTick");
                tick.toggle();
                tick.toggled();
                test.check(recipes(test).current.steps[0].ticked, "the step is not ticked");
            },
            delay: 800
        },
        {
            name: "screenshot staged recipe",
            run: () => test.shot("09w-recipe-steam")
        },
        {
            name: "the recipe takes out what it set",
            run: () => action(test, "recipeRemove").trigger(),
            until: () => !recipes(test).current.used,
            then: () => {
                changes(test).unstage("allow:steam");
                changes(test).unstage("allow:steam-unwrapped");
                test.check(changes(test).count === test.stagedBefore, "something is left of the recipe");
            }
        }
    ];
}

function battery(test) {
    return [
        {
            name: "a recipe finds the tool that is in its way",
            run: () => {
                const refused = changes(test).stage_option(PROFILES, "boolean", "true");
                test.check(refused === "", PROFILES + ": " + refused);
                test.app.showSection("recipes");
                test.app.sectionPages.recipes.show("battery");
            },
            timeout: 300000,
            until: () => isRead(test, "battery") && test.findChild(page(test), "question_tool") !== null,
            then: () => {
                test.check(recipes(test).error === "", "battery: " + recipes(test).error);
                test.check(row(test, PROFILES).state === "staged", "the staged value does not count: " + JSON.stringify(recipes(test).current.rows));
                answer(test, "tool", "tlp");
                turnOn(test, "limit");
            },
            delay: 600
        },
        {
            name: "nothing is staged while both would run",
            until: () => test.findChild(page(test), "recipeConflict") !== null,
            then: () => {
                test.check(recipes(test).current.conflicts[0].option === PROFILES, "conflicts: " + JSON.stringify(recipes(test).current.conflicts));
                test.check(!action(test, "recipeStage").enabled, "two tools for the same can be staged");
                test.check(row(test, LIMIT)?.then === "80", "the limit is not for the battery of this computer: " + JSON.stringify(recipes(test).current.rows));
            }
        },
        {
            name: "screenshot conflict of a recipe",
            run: () => test.shot("09w-recipe-conflict")
        },
        {
            name: "the other tool is turned off on request",
            run: () => test.findChild(page(test), "recipeConflict").actions[0].trigger(),
            until: () => action(test, "recipeStage").enabled,
            then: () => action(test, "recipeStage").trigger()
        },
        {
            name: "only one tool is left on",
            until: () => recipes(test).current.done && recipes(test).current.used,
            then: () => {
                test.check(changes(test).setting(PROFILES, "").input === "false", PROFILES + " is still on");
                test.check(changes(test).setting(TLP, "").input === "true", "TLP is not staged");
                test.check(changes(test).preview().includes("STOP_CHARGE_THRESH_BAT0"), "no limit in the preview:\n" + changes(test).preview());
            },
            delay: 600
        },
        {
            name: "screenshot result of a recipe",
            run: () => test.shot("09w-recipe-battery")
        },
        {
            name: "the second recipe leaves nothing behind",
            run: () => action(test, "recipeRemove").trigger(),
            until: () => !recipes(test).current.used,
            then: () => {
                test.check(changes(test).count === test.stagedBefore, "something is left of the recipe: " + changes(test).count);
                test.app.showSection("options");
            }
        }
    ];
}
