.pragma library
.import "ownfiles.js" as OwnFiles

const added = "figlet";
const systemPackages = "environment.systemPackages";

function lists(test) {
    return OwnFiles.own(test).lists;
}

function button(test, name) {
    return test.findChild(OwnFiles.top(test), name);
}

function myFile(test) {
    return button(test, "addPackage").myFile;
}

function open(test, name, attr, adding) {
    return {
        name: name + ": the files with package lists are found",
        run: () => test.app.showPackage(attr),
        timeout: 600000,
        until: () => {
            if (OwnFiles.top(test).adding !== undefined)
                return !lists(test).looking;

            if (adding)
                myFile(test).trigger();
            else if (button(test, "removeFromMyFile").visible)
                button(test, "removeFromMyFile").clicked();

            return false;
        },
        then: () => {
            const place = lists(test).places[0];
            test.check(lists(test).error === "", "lists: " + lists(test).error);
            test.check(place && place.file === "configuration.nix" && place.option === systemPackages && !place.fresh && place.refusal === "", "places: " + JSON.stringify(lists(test).places));
        },
        delay: 600
    };
}

function plan(test, name, line) {
    return {
        name: name + ": the change is shown first",
        run: () => test.findText(OwnFiles.top(test), "listPlace", "configuration.nix").clicked(),
        timeout: 600000,
        until: () => OwnFiles.planned(test),
        then: () => {
            const own = OwnFiles.own(test);
            test.check(own.plan.length === 1 && OwnFiles.diffOf(test, "configuration.nix").includes(line), "plan: " + JSON.stringify(own.plan) + own.error);
        },
        delay: 500
    };
}

function settled(test, name, installed) {
    return {
        name: name + ": the installed packages follow",
        timeout: 600000,
        until: () => test.app.packageModel.details(added).installed === installed
    };
}

function steps(test) {
    return [open(test, "own list add", added, true),
        {
            name: "screenshot own list places",
            run: () => test.shot("09v-own-list-places"),
            delay: 400
        },
        plan(test, "own list add", "+  environment.systemPackages = [ pkgs.git pkgs.figlet ];"), ...OwnFiles.write(test, "own list add", "09v-own-list-add"), settled(test, "own list add", true),
        {
            name: "own list add: a listed package is not offered again",
            run: () => test.check(button(test, "removeFromMyFile").visible && !myFile(test).enabled, "figlet can be added again"),
            delay: 400
        },
        {
            name: "screenshot package of an own file",
            run: () => test.shot("09v-own-list-package"),
            delay: 400
        },
        open(test, "own list remove", added, false), plan(test, "own list remove", "+  environment.systemPackages = [ pkgs.git ];"), ...OwnFiles.write(test, "own list remove", "09v-own-list-remove"), settled(test, "own list remove", false), open(test, "own list of git", "git", false),
        {
            name: "own list of git: the list of a user is named",
            run: () => {
                const inHome = lists(test).elsewhere.some(other => other.option === "home-manager.users.alice.home.packages");
                test.check(inHome === test.app.systemModel.home_users.length > 0, "elsewhere: " + JSON.stringify(lists(test).elsewhere));
                test.shot("09v-own-list-elsewhere");
            },
            delay: 400
        },
        {
            name: "own list: a package that nixpkgs lacks is refused",
            run: () => test.app.ownFilesModel.look_for_lists("noSuchPackage", [""], true),
            timeout: 120000,
            until: () => !lists(test).looking,
            then: () => {
                test.check(lists(test).error.includes("has no noSuchPackage") && lists(test).places.length === 0, "lists: " + JSON.stringify(lists(test)));
                test.app.showSection("checkup");
            }
        }
    ];
}
