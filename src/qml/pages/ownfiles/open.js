.pragma library
.import "../entries/open.js" as Pages

// From here on the files are changed. A write that fails leaves them, and what was typed is still needed.
function isWritten(stage) {
    return ["checking", "done", "different", "remains", "broken", "unknown"].includes(stage);
}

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

function write(app, info, draftKey) {
    const draft = app.unstagedDrafts[draftKey];
    const locations = info.locations || [];
    app.checkupModel.list_places({
        name: info.name,
        type: info.type,
        input: draft.text,
        mode: draft.mode,
        priority: draft.priority,
        host: draft.host,
        files: locations.filter(location => location.local).map(location => location.file),
        merged: info.merges && locations.length > 0 && typeof info.valueInput === "string" ? info.valueInput : null
    });
    Pages.push(app, "../ownfiles/MovePage.qml", {
        app: app,
        option: info.name,
        draftKey: draftKey,
        draft: JSON.stringify(draft)
    });
}

function adopt(app) {
    app.checkupModel.plan_adoption();
    review(app);
}

function rename(app, renamings) {
    app.checkupModel.plan_renames(renamings);
    review(app);
}

function editExpression(app, option, location, expression) {
    Pages.push(app, "../ownfiles/ExpressionPage.qml", {
        app: app,
        option: option,
        location: location,
        expression: expression
    });
}

function remove(app, option, location) {
    app.checkupModel.plan_removal(option, location.file);
    review(app);
}

function review(app) {
    Pages.push(app, "../ownfiles/ReviewPage.qml", {
        app: app
    });
}
