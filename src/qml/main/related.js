.pragma library
.import "../pages/recipes/words.js" as Words
.import "helpers.js" as Helpers
.import "recipes.js" as Recipes

const MOST = 3;

// Recipes that cannot be used here drop out afterwards, and must not take the place of other hits.
const ENOUGH = 100;

function find(app, options, query) {
    const usable = Recipes.usable(app).map(recipe => recipe.id);
    return options.related(query, ENOUGH).filter(hit => hit.kind !== "recipe" || usable.includes(hit.target)).slice(0, MOST);
}

function title(hit) {
    return hit.kind === "recipe" ? Words.translate(hit.title) : hit.label;
}

function reason(hit) {
    const words = hit.words.join(", ");
    return hit.label.length > 0 ? Helpers.fill(qsTr("%1 · found by %2"), hit.title, words) : Helpers.fill(qsTr("Found by %1"), words);
}

// Whoever types a name with a dot knows it.
function isFolded(query) {
    return query.includes(".");
}

function foldedText(count) {
    return count === 1 ? qsTr("Show 1 Hit by Task") : qsTr("Show %1 Hits by Task").arg(count);
}

// The one place that knows where a hit leads. `options` is the model that found it.
function open(app, options, hit) {
    if (hit.kind === "recipe")
        Recipes.show(app, hit.target);
    else
        app.showOption(hit.target, options);
}
