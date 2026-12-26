.pragma library
.import "../../main/related.js" as Related
.import "../recipes/words.js" as Words

const NOWHERE = -1;

// 0 is the best place a word can be found in.
function place(recipe, word) {
    const title = [Words.translate(recipe.title), recipe.title].join(" ").toLowerCase();
    const keywords = recipe.keywords.toLowerCase();
    const starts = text => (" " + text).includes(" " + word);

    if (starts(title))
        return 0;
    if (starts(keywords))
        return 1;
    if (title.includes(word) || keywords.includes(word))
        return 2;
    return Words.matches(recipe, word) ? 3 : NOWHERE;
}

function find(app, query) {
    const recipes = app.recipesModel?.list ?? [];
    const words = query.toLowerCase().split(/\s+/).filter(word => word.length > 0);
    const ranked = recipes.map((recipe, position) => ({
                recipe: recipe,
                position: position,
                places: words.map(word => place(recipe, word))
            })).filter(entry => !entry.places.includes(NOWHERE));

    if (ranked.length === 0)
        return byIntent(app, recipes, query);

    const sum = entry => entry.places.reduce((total, found) => total + found, 0);
    const lacks = entry => entry.recipe.missing === null ? 0 : 1;
    return ranked.sort((a, b) => lacks(a) - lacks(b) || sum(a) - sum(b) || a.position - b.position).map(entry => entry.recipe);
}

// A goal in the user's own words has some that no recipe holds.
function byIntent(app, recipes, query) {
    if (Related.isFolded(query))
        return [];

    const hits = app.optionModel?.related(query, Related.ENOUGH) ?? [];
    return hits.filter(hit => hit.kind === "recipe").map(hit => recipes.find(recipe => recipe.id === hit.target)).filter(recipe => recipe !== undefined);
}
