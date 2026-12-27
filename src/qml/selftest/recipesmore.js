.pragma library
.import "../main/recipes.js" as Recipes
.import "../pages/overview/results.js" as Results
.import "../pages/recipes/words.js" as Words

const KEY = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl selftest";
const KEYS = ".openssh.authorizedKeys.keys";
const LONG = 300000;

function recipes(test) {
    return test.app.recipesModel;
}

function changes(test) {
    return test.app.changeModel;
}

function page(test) {
    return test.app.pageStack.currentItem;
}

function part(test, question, name) {
    return test.findChild(test.findChild(page(test), "question_" + question), name);
}

function action(test, name) {
    return page(test).actions.find(action => action.objectName === name);
}

function row(test, option) {
    return recipes(test).current.rows.find(row => row.name === option);
}

function isRead(test, id) {
    return recipes(test).error !== "" || recipes(test).current?.id === id && recipes(test).current.known && !recipes(test).looking;
}

function type(test, question, text) {
    const field = part(test, question, "answerField");
    field.text = text;
    field.textEdited();
}

function steps(test) {
    return [].concat(search(test), ssh(test), nvidia(test), docker(test), looks(test));
}

function search(test) {
    return [
        {
            name: "every recipe is found by its title and its words",
            run: () => {
                test.stagedBefore = changes(test).count;
                test.app.showSection("recipes");
            },
            timeout: LONG,
            until: () => recipes(test).list !== null,
            then: () => {
                for (const recipe of recipes(test).list) {
                    test.check(!["option", "package"].includes(recipe.missing?.kind), recipe.id + " does not work: " + JSON.stringify(recipe.missing));

                    for (const query of [recipe.title].concat(recipe.keywords.split(" "))) {
                        test.check(Words.matches(recipe, query), "the page does not find " + recipe.id + " by " + query);
                        test.check(Results.recipeGroup(test.app, query).total > 0, "the overview finds no recipe by " + query);
                    }

                    const named = Results.recipeGroup(test.app, recipe.title).items;
                    test.check(named.some(item => item.open.id === recipe.id), "the overview does not find " + recipe.id);
                }
            }
        }
    ];
}

function ssh(test) {
    return [
        {
            name: "a recipe refuses to lock everyone out",
            run: () => Recipes.show(test.app, "ssh-login"),
            timeout: LONG,
            until: () => isRead(test, "ssh-login") && test.findChild(page(test), "recipeRefusal") !== null,
            then: () => {
                test.check(recipes(test).error === "", "ssh-login: " + recipes(test).error);
                test.check(!action(test, "recipeStage").enabled, "a login without a key and a password can be staged");
                type(test, "key", "-----BEGIN OPENSSH PRIVATE KEY-----");
                test.check(part(test, "key", "questionProblem").visible, "a private key is taken");
                test.check(!action(test, "recipeStage").enabled, "a private key can be staged");
            },
            delay: 600
        },
        {
            name: "screenshot refused recipe",
            run: () => test.shot("09x-recipe-refused")
        },
        {
            name: "a typed key is staged for the user",
            run: () => {
                // Earlier steps staged this one, and a recipe that replaces it takes it along on Remove.
                recipes(test).keep("services.openssh.enable", true);
                type(test, "key", KEY);
            },
            until: () => action(test, "recipeStage").enabled,
            then: () => action(test, "recipeStage").trigger()
        },
        {
            name: "the key is in the changes",
            until: () => recipes(test).current.done && recipes(test).current.used,
            then: () => {
                const text = changes(test).preview();
                test.check(text.includes(KEY), "the key is not in the file:\n" + text);
                test.check(recipes(test).current.rows.some(row => row.name.endsWith(KEYS) && row.state === "staged"), "the key is not set: " + JSON.stringify(recipes(test).current.rows));
                action(test, "recipeRemove").trigger();
            }
        },
        {
            name: "the key is taken out again",
            until: () => !recipes(test).current.used,
            then: () => test.check(changes(test).count === test.stagedBefore, "something is left of the recipe: " + changes(test).count)
        }
    ];
}

function nvidia(test) {
    const proposal = () => test.findChild(test.app.pageStack.items[0], "proposal-nvidia");

    return [
        {
            name: "the hardware check opens the recipe for the graphics card",
            run: () => test.app.showSection("actions"),
            timeout: LONG,
            until: () => proposal() !== null,
            then: () => test.findChild(proposal(), "followProposal").clicked()
        },
        {
            name: "the licence of an old driver is left to the user",
            timeout: LONG,
            until: () => isRead(test, "nvidia"),
            then: () => {
                test.check(recipes(test).error === "", "nvidia: " + recipes(test).error);
                test.check(recipes(test).current.missing === null, "the card is not found: " + JSON.stringify(recipes(test).current.missing));
                part(test, "card", "answerPicker").picked("kepler");
                const step = test.findChild(page(test), "step_license");
                test.check(step !== null && test.findChild(step, "stepMust").visible, "nobody asks for the licence");
                test.check(!changes(test).preview().includes("acceptLicense"), "the licence was accepted");
            },
            delay: 600
        },
        {
            name: "screenshot graphics recipe",
            run: () => test.shot("09x-recipe-nvidia")
        }
    ];
}

function docker(test) {
    return [
        {
            name: "a group with root rights is named",
            run: () => Recipes.show(test.app, "containers"),
            timeout: LONG,
            until: () => isRead(test, "containers"),
            then: () => {
                test.check(recipes(test).error === "", "containers: " + recipes(test).error);
                part(test, "engine", "answerPicker").picked("docker");
                test.check(test.findChild(page(test), "recipeGroups").text.includes("docker"), "the rights of the group are not told");
                test.check(recipes(test).current.effect === "login", "nobody says that a new login is needed");
                test.check(recipes(test).current.rows.some(row => row.name.endsWith(".extraGroups") && row.then.includes("docker")), "the user does not join: " + JSON.stringify(recipes(test).current.rows));
            },
            delay: 600
        },
        {
            name: "screenshot containers recipe",
            run: () => test.shot("09x-recipe-docker")
        }
    ];
}

// Pages that need no more than a look.
function looks(test) {
    const ids = ["printing", "bluetooth", "virtual-machines", "tailscale", "share-files", "free-space", "plasma", "terminal-tools", "smart-home"];

    const shown = ids.map(id => [
            {
                name: "the recipe " + id + " can be staged",
                run: () => Recipes.show(test.app, id),
                timeout: LONG,
                until: () => isRead(test, id),
                then: () => {
                    test.check(recipes(test).error === "", id + ": " + recipes(test).error);
                    test.check(action(test, "recipeStage").enabled, id + " cannot be staged: " + JSON.stringify(recipes(test).current));
                },
                delay: 600
            },
            {
                name: "screenshot recipe " + id,
                run: () => test.shot("09x-recipe-" + id)
            }
        ]);

    return [].concat(...shown, [
        {
            name: "looking at recipes changes nothing",
            run: () => test.app.showSection("options"),
            then: () => test.check(changes(test).count === test.stagedBefore, "changes are left: " + changes(test).count)
        }
    ]);
}
