.pragma library
.import "../../main/helpers.js" as Helpers
.import "../entries/open.js" as Pages

// The model holds one tree, so an open page is used again.
function show(app, begin) {
    const page = Array.from(app.pageStack.items).find(item => item.isDependencies === true);

    begin(app.dependenciesModel);

    if (page) {
        Helpers.popTo(app.pageStack, page);
        page.reset();
    } else {
        Pages.push(app, "../installed/DependenciesPage.qml", {
            app: app
        });
    }
}

function showPath(app, path) {
    show(app, model => model.begin(path));
}

function showInstalled(app, name) {
    show(app, model => model.begin_named(name, "", false));
}

// `change` is a package of the impact report.
function showStaged(app, change) {
    const version = change.new.find(version => !change.old.includes(version)) ?? change.new[0];
    show(app, model => model.begin_named(change.name, version, true));
}
