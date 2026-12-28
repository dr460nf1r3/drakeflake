.pragma library
.import "../pages/overview/results.js" as Results

let hit = null;

function list(test) {
    return test.app.sectionPages.options.flickable;
}

function hits(groups, key) {
    const found = groups.find(group => group.key === key);
    return found ? found.items.length : 0;
}

function steps(test) {
    return [
        {
            name: "overview page",
            run: () => test.app.showSection("overview"),
            delay: 1000
        },
        {
            name: "overview search",
            run: () => {
                test.shot("01b-overview");
                const tiles = test.findChild(test.app.pageStack.items[0].flickable, "sectionTiles");
                test.check(tiles.entries.length === 12 && tiles.entries.some(entry => entry.name === "docs") && !tiles.entries.some(entry => entry.name === "settings"), "tiles: " + tiles.entries.map(entry => entry.name));

                if (test.app.generationsModel.generations.length > 0)
                    test.check(/^(Generation \d|The running system)/.test(test.findChild(test.app.pageStack.items[0].flickable, "runningLabel").text), "the running generation is not shown");
                test.check(test.app.pageStack.items[0].search.typing === false, "the overview took the keyboard focus");
                const ssh = Results.groups(test.app, "openssh");
                test.check(hits(ssh, "options") > 0, "overview search: no options for openssh");
                test.check(hits(ssh, "packages") > 0, "overview search: no packages for openssh");
                test.check(hits(Results.groups(test.app, "inputs"), "pages") > 0, "overview search: the Inputs page is not found");

                if (test.app.systemModel.capabilities.rebuild.length > 0)
                    test.check(hits(Results.groups(test.app, "rebuild"), "actions") > 0, "overview search: no rebuild actions");
                test.log("overview search: " + Results.rows(ssh).length + " rows for openssh");
            }
        },
        {
            name: "overview dropdown",
            run: () => test.app.pageStack.items[0].search.searchFor("ssh"),
            delay: 1500
        },
        {
            name: "screenshot overview dropdown",
            run: () => {
                test.check(test.app.pageStack.items[0].search.rows.length > 0, "overview dropdown is empty");
                test.shot("01c-overview-search");
            },
            delay: 1000
        },
        {
            name: "overview heading reachable by keyboard",
            run: () => {
                const search = test.app.pageStack.items[0].search;
                const first = search.rows.findIndex((row, index) => index > 0 && !row.header && Results.selectable(search.rows[index - 1]) && search.rows[index - 1].header);
                test.check(first > 0, "no group of the dropdown has a heading that opens a full list");
                search.current = first;
                search.move(-1);
                const heading = search.rows[search.current];
                test.check(search.current === first - 1 && heading.header, "Up does not reach the group heading above row " + first);
                test.check(Results.targetOf(heading) === heading.group.moreOpen, "Enter on a heading does not open its full list");
                search.move(1);
                test.check(search.current === first, "Down does not return from the heading");
            }
        },
        {
            name: "overview search cleared",
            run: () => test.app.pageStack.items[0].search.searchFor("")
        },
        {
            name: "a hit is marked in its list",
            run: () => {
                const search = test.app.pageStack.items[0].search;
                search.searchFor("openssh enable");
                hit = search.groups.find(group => group.key === "options").items[1].open;
                search.open(hit);
            },
            until: () => test.app.pageStack.depth === 2 && list(test).currentIndex >= 0,
            then: () => {
                test.check(list(test).currentItem.name === hit.name, "the list marks " + list(test).currentItem.name + " for " + hit.name);
                test.check(test.app.pageStack.items[1].optionName === hit.name, "the details show another option");
                test.shot("01e-overview-hit");
            },
            delay: 800
        },
        {
            name: "the list is whole again",
            run: () => {
                test.app.optionQuery = "";
                test.app.optionModel.search("");
                test.app.showSection("overview");
            },
            delay: 300
        }
    ];
}

function flakeSource(test) {
    const search = () => test.app.pageStack.items[0].search;
    const answered = query => test.app.searchModel.flake_hits.query === query && !test.app.searchModel.searching;
    const sourceItems = () => {
        const found = search().groups.find(group => group.key === "source");
        return found ? found.items : [];
    };

    return [
        {
            name: "flake search: overview",
            run: () => test.app.showSection("overview"),
            delay: 800
        },
        {
            name: "flake search: attribute",
            run: () => search().searchFor("hostname"),
            timeout: 30000,
            until: () => answered("hostname"),
            then: () => {
                const hit = sourceItems().find(item => item.title === "networking.hostName" && item.subtitle.indexOf("configuration.nix:") === 0);
                test.check(hit !== undefined, "networking.hostName not found in configuration.nix: " + JSON.stringify(sourceItems()));
                test.check(hit.open.kind === "source" && hit.open.file.endsWith("/configuration.nix") && hit.open.line > 1, "hit opens " + JSON.stringify(hit.open));
            }
        },
        {
            name: "flake search: selection stays when results arrive",
            run: () => {
                search().move(1);
                search().move(1);
                const chosen = Results.rowKey(search().rows[search().current]);
                search().update();
                test.check(Results.rowKey(search().rows[search().current]) === chosen, "the selection moved off " + chosen + " when results arrived");
            }
        },
        {
            name: "screenshot flake search",
            run: () => test.shot("01d-overview-flake-search"),
            delay: 800
        },
        {
            name: "flake search: value in a list",
            run: () => search().searchFor("pkgs.git"),
            timeout: 30000,
            until: () => answered("pkgs.git"),
            then: () => {
                const hit = test.app.searchModel.flake_hits.hits.find(found => found.kind === "value" && found.path === "environment.systemPackages");
                test.check(hit !== undefined, "pkgs.git not found as a value: " + JSON.stringify(test.app.searchModel.flake_hits));
                test.check(search().current === search().rows.findIndex(row => !row.header), "a new query kept the selection of the old one at " + search().current);
            }
        },
        {
            name: "flake search: no hits",
            run: () => search().searchFor("zz-no-such-word"),
            timeout: 30000,
            until: () => answered("zz-no-such-word"),
            then: () => {
                test.check(test.app.searchModel.flake_hits.total === 0, "hits for nonsense: " + JSON.stringify(test.app.searchModel.flake_hits));
                test.check(sourceItems().length === 0, "source group shown without hits");
                search().searchFor("");
            }
        }
    ];
}
