.pragma library
.import "../entries/open.js" as Pages

const listOrigins = ["system-packages", "home-packages", "user-packages"];

function canAdd(details, installed) {
    return details.pkgState === "" && details.info.state === "ready" && !installed;
}

// Installed packages are known by their own name, which can be a part of the attribute.
function canRemove(details) {
    const names = [details.attr, details.attr.split(".").pop(), details.attr.replace(/\./g, "-")];
    return details.pkgState === "" && details.info.state === "ready" && names.some(name => details.packages.details(name).installed === true);
}

// `reasons` are those of a store path whose name is `name`.
function isListed(packages, name, reasons) {
    const direct = reasons.chains.some(reason => listOrigins.includes(reason.origin) && ["system-path", "home-manager-path", "user-environment"].includes(reason.chain[reason.chain.length - 2]));

    if (!direct)
        return false;

    return isKnown(packages, name);
}

// The selected system has the package under this name.
function isKnown(packages, name) {
    const info = packages.details(name);
    return info.installed === true && (info.known === true || packages.size === 0);
}

function add(app, attr, place) {
    open(app, attr, [place], true);
}

function remove(app, attr) {
    open(app, attr, [""].concat(app.packageModel.users.map(user => user.place)), false);
}

function open(app, attr, places, adding) {
    app.ownFilesModel.look_for_lists(attr, places, adding);
    Pages.push(app, "../packages/OwnListPage.qml", {
        app: app,
        attr: attr,
        adding: adding
    });
}
