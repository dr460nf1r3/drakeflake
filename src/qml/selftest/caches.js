.pragma library

const COMMUNITY = "https://nix-community.cachix.org";
const NIXOS = "https://cache.nixos.org";

function steps(test) {
    const model = () => test.app.inputsModel;
    const page = () => test.app.pageStack.items[0];
    const row = address => model().caches.rows.find(cache => cache.address === address);
    const sheet = () => page().cacheSheet;
    const field = name => test.findChild(sheet().contentItem, name);
    const press = name => sheet().customFooterActions.find(action => action.objectName === name).trigger();

    return [
        {
            name: "binary caches of the host and of this machine",
            run: () => test.app.showSection("caches"),
            timeout: 120000,
            until: () => model().caches.loaded,
            then: () => {
                const caches = model().caches;
                test.check(caches.error === "" && caches.local_error === "", "caches: " + caches.error + caches.local_error);
                test.check(row(NIXOS).host && row(NIXOS).here, "the cache of NixOS: " + JSON.stringify(row(NIXOS)));
                test.check(!row(COMMUNITY).host && row(COMMUNITY).here_lacks_key, "the cache without a key: " + JSON.stringify(row(COMMUNITY)));
            },
            delay: 500
        },
        {
            name: "the way back leads to where the caches were opened",
            run: () => {
                const back = () => page().actions.find(action => action.objectName === "cachesBack");
                test.app.showSection("installed");
                test.app.showSection("caches");
                test.check(back().text === "Back to Installed", "the way back is " + back().text);
                back().trigger();
                test.check(test.app.section === "installed", "the way back led to " + test.app.section);
                test.app.showSection("inputs");
                test.app.showSection("caches");
                test.check(back().text === "Back to Inputs", "the way back is " + back().text);
            },
            delay: 500
        },
        {
            name: "a cache is tested",
            skip: () => test.offline,
            run: () => model().test_cache(NIXOS),
            until: () => row(NIXOS).test !== null && !row(NIXOS).test.running,
            then: () => test.check(row(NIXOS).test.priority === 40 && row(NIXOS).test.store_dir === "/nix/store", "test: " + JSON.stringify(row(NIXOS).test)),
            delay: 500
        },
        {
            name: "screenshot binary caches",
            run: () => test.shot("09r-caches"),
            delay: 300
        },
        {
            name: "a key that is none is refused",
            run: () => {
                sheet().openFor(COMMUNITY, "nix-community.cachix.org-1:short");
                press("stageCache");
            },
            then: () => {
                test.check(field("cacheError").visible, "a short key was accepted");
                test.check(test.app.changeModel.option_state("nix.settings.substituters") === "", "a cache without its key is staged");
            },
            delay: 300
        },
        {
            name: "Cachix gives the key of a cache",
            skip: () => test.offline,
            run: () => {
                field("newCacheAddress").text = "nix-community";
                press("lookUpCache");
            },
            until: () => !model().caches.looking,
            then: () => {
                test.check(field("newCacheAddress").text === COMMUNITY, "address: " + field("newCacheAddress").text);
                test.check(field("newCacheKey").text.startsWith("nix-community.cachix.org-1:"), "key: " + field("newCacheKey").text);
            },
            delay: 500
        },
        {
            name: "screenshot add cache",
            run: () => test.shot("09r-add-cache"),
            delay: 500
        },
        {
            name: "a cache is staged with its key",
            run: () => {
                field("knownCaches").picked(COMMUNITY);
                press("stageCache");
            },
            then: () => {
                const changes = test.app.changeModel;
                test.check(changes.staged_input("nix.settings.substituters") === COMMUNITY, "address: " + changes.staged_input("nix.settings.substituters"));
                test.check(changes.staged_input("nix.settings.trusted-public-keys").startsWith("nix-community.cachix.org-1:"), "key: " + changes.staged_input("nix.settings.trusted-public-keys"));
                changes.unstage("option:nix.settings.substituters");
                changes.unstage("option:nix.settings.trusted-public-keys");
            },
            delay: 300
        }
    ];
}
