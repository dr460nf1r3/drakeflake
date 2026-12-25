.pragma library
.import "../entries/open.js" as Pages

function change(app, info, location, input) {
    Pages.push(app, "../ownfiles/ChangePage.qml", {
        app: app,
        info: info,
        location: location,
        input: input
    });
}

function move(app, option) {
    app.checkupModel.list_targets(option);
    Pages.push(app, "../ownfiles/MovePage.qml", {
        app: app,
        option: option
    });
}

function rename(app, renamings) {
    app.checkupModel.plan_renames(renamings);
    review(app);
}

function review(app) {
    Pages.push(app, "../ownfiles/ReviewPage.qml", {
        app: app
    });
}
