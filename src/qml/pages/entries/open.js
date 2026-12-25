.pragma library
.import "../../main/helpers.js" as Helpers

// The component belongs to the window. One made inside a page would end with that page, and its child pages with it.
function push(app, file, properties) {
    const component = Qt.createComponent(file);

    if (component.status !== 1) {
        console.warn("cannot open " + file + ": " + component.errorString());
        return;
    }

    Helpers.push(app.pageStack, app.createPage(component, properties));
}

// Pages after `below` are closed first. Without it the new page comes last.
function pushAfter(app, below, file, properties) {
    if (below)
        Helpers.popTo(app.pageStack, below);

    push(app, file, properties);
}

function showEntries(app, options, name, below) {
    const parentName = options.entry_parent(name);

    if (parentName.length > 0)
        pushAfter(app, below, "EntriesPage.qml", {
            app: app,
            options: options,
            parentName: parentName
        });
}

function showEntry(app, options, entry, parentName, below, isNew) {
    pushAfter(app, below, "EntryPage.qml", {
        app: app,
        options: options,
        entry: entry,
        parentName: parentName,
        fresh: isNew
    });
}
