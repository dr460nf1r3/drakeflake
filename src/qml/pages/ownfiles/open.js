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
    app.ownFilesModel.list_targets(option);
    Pages.push(app, "../ownfiles/MovePage.qml", {
        app: app,
        option: option
    });
}

// The value of all files together. Nothing when only a default is there.
function mergedInput(info) {
    return info.merges && info.locations?.length > 0 && typeof info.valueInput === "string" ? info.valueInput : null;
}

function write(app, info, draftKey) {
    const draft = app.unstagedDrafts[draftKey];
    app.ownFilesModel.list_places({
        name: info.name,
        type: info.type,
        input: draft.text,
        mode: draft.mode,
        priority: draft.priority,
        host: draft.host,
        files: (info.locations || []).filter(location => location.local).map(location => location.file),
        merged: mergedInput(info)
    });
    Pages.push(app, "../ownfiles/MovePage.qml", {
        app: app,
        option: info.name,
        draftKey: draftKey,
        draft: JSON.stringify(draft)
    });
}

function adopt(app) {
    app.ownFilesModel.plan_adoption();
    review(app);
}

function rename(app, renamings) {
    app.ownFilesModel.plan_renames(renamings);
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
    app.ownFilesModel.plan_removal(option, location.file);
    review(app);
}

function review(app) {
    Pages.push(app, "../ownfiles/OwnReviewPage.qml", {
        app: app
    });
}
