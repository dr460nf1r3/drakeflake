.pragma library
.import "../../main/helpers.js" as Helpers

function label(draft) {
    if (draft.customised)
        return qsTr("%1 (customised package)").arg(draft.name);

    return draft.specialisation.length > 0 ? Helpers.fill(qsTr("%1 in specialisation %2"), draft.name, draft.specialisation) : draft.name;
}

function open(app, draft) {
    if (draft.customised)
        app.showCustomise(draft.name);
    else
        app.showOption(draft.name, null, draft.specialisation);
}
