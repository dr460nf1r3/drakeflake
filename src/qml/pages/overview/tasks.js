.pragma library
.import "../../main/related.js" as Related

function found(app, query) {
    const system = app.optionModel.related(query, Related.MOST).map(hit => ({
                hit: hit,
                home: false
            }));

    if (!app.hasHomeManager || app.homeModel.size === 0)
        return system;

    // Both models find the same recipes.
    const home = app.homeModel.related(query, Related.MOST).filter(hit => !system.some(other => other.hit.target === hit.target));

    return system.concat(home.map(hit => ({
                hit: hit,
                home: true
            }))).slice(0, Related.MOST);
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
            kind: "unfold"
        },
        items: isFolded ? [] : hits.map(entry => ({
                    title: Related.title(entry.hit),
                    subtitle: Related.reason(entry.hit),
                    trailing: "",
                    mono: entry.hit.label.length > 0,
                    open: {
                        kind: "related",
                        hit: entry.hit,
                        home: entry.home
                    }
                }))
    };
}
