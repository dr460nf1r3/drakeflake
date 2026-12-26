.pragma library
.import "../../main/related.js" as Related

// Recipes have a group of their own.
function found(app, query) {
    const options = model => model.related(query, Related.ENOUGH).filter(hit => hit.kind !== "recipe").slice(0, Related.MOST);
    const system = options(app.optionModel).map(hit => ({
                hit: hit,
                home: false
            }));

    if (!app.hasHomeManager || app.homeModel.size === 0)
        return system;

    return system.concat(options(app.homeModel).map(hit => ({
                hit: hit,
                home: true
            }))).slice(0, Related.MOST);
}

function place(app, isHome) {
    if (isHome)
        return qsTr("Home Manager");

    return app.systemModel.kind === "darwin" ? qsTr("nix-darwin") : qsTr("NixOS");
}

function group(app, query, isUnfolded) {
    const hits = found(app, query);
    const isFolded = Related.isFolded(query) && !isUnfolded;

    return {
        key: "tasks",
        title: qsTr("By Task"),
        total: hits.length,
        more: isFolded && hits.length > 0 ? Related.foldedText(hits.length) : "",
        moreOpen: {
            kind: "unfold",
            group: "tasks"
        },
        items: isFolded ? [] : hits.map(entry => ({
                    title: entry.hit.label,
                    subtitle: Related.reason(entry.hit),
                    trailing: "",
                    // One name can be an option of the system and of the home.
                    tag: app.hasHomeManager ? place(app, entry.home) : "",
                    mono: true,
                    open: {
                        kind: "related",
                        hit: entry.hit,
                        home: entry.home
                    }
                }))
    };
}
