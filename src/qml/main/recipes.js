.pragma library

// The recipes that work with the loaded configuration. None while its options are unknown.
function usable(app) {
    return (app.recipesModel?.list ?? []).filter(recipe => recipe.missing === null);
}

function show(app, id) {
    app.showSection("recipes");
    app.sectionPages.recipes.show(id);
}
