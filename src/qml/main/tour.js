.pragma library
.import "helpers.js" as Helpers
.import "operations.js" as Operations

const names = ["welcome", "find", "read", "stage", "review", "apply", "end"];

function title(step) {
    switch (step) {
    case "find":
        return qsTr("Find an Option");
    case "read":
        return qsTr("Read What It Does");
    case "stage":
        return qsTr("Stage a Value");
    case "review":
        return qsTr("Review the File");
    case "apply":
        return qsTr("Where to Apply");
    case "end":
        return qsTr("The End of the Tour");
    default:
        return qsTr("Change One Setting");
    }
}

function text(step, view) {
    switch (step) {
    case "find":
        return findText(view);
    case "read":
        return Helpers.fill(qsTr("Current Value shows what %1 has now. Below it, Set in: names the file that sets it. Without that line the option has its default."), shownName(view));
    case "stage":
        return stageText(view);
    case "review":
        return view.previewed ? qsTr("This is the file the app would write. It is not written yet.") : qsTr("Pending Changes lists everything that is staged. Press Review and Apply… to see the file the app would write.");
    case "apply":
        return applyText(view.system);
    case "end":
        return endText(view);
    default:
        return Helpers.fill(qsTr("Find an option of %1, stage a value, review the file and see where to apply it. Nothing changes before an apply, and the tour never applies."), view.system.host);
    }
}

// The list of the Home Manager page leaves out the user, so the tour names what is on screen.
function shownName(view, name = view.option) {
    const prefix = "home-manager.users." + view.system.home_user + ".";
    return name.startsWith(prefix) ? name.slice(prefix.length) : name;
}

function findText(view) {
    const suggestion = view.suggestion;

    if (suggestion === null)
        return qsTr("Type a word into the search field, for example shell, and open an option in the list.");

    const open = suggestion.set ? qsTr("Open %1 in the list. Your configuration sets it already, which is fine for the tour.") : qsTr("Open %1 in the list. It turns on a system monitor.");
    return [Helpers.fill(open, shownName(view, suggestion.name)), qsTr("Any other option works too.")].join(" ");
}

function stageText(view) {
    if (view.staged)
        return qsTr("The change is staged. Your flake is still the same.");
    if (view.stagedBefore)
        return qsTr("This option was staged before, so the tour leaves it alone.");
    if (!view.editable)
        return qsTr("This option cannot be set here. Go back and open another one.");
    return view.typed ? qsTr("Press Stage Change. It puts the value on a list and writes nothing to your flake.") : qsTr("Choose another value under Change.");
}

function applyText(system) {
    if (!system.capabilities.apply.includes("switch"))
        return [qsTr("Save writes the file."), saveOnlyText(system)].join(" ");

    const applies = system.kind === "home" ? qsTr("Apply writes the file, builds your home and switches to it. It needs no password.") : system.kind === "darwin" ? qsTr("Apply writes the file, builds the system and switches to it. macOS asks for your password in a dialog.") : qsTr("Apply writes the file, builds the system and switches to it. It asks for your password.");
    const asks = system.capabilities.review.includes("switch") ? [qsTr("Between the build and the switch it asks once more.")] : [];
    return [applies, ...asks, qsTr("The list next to Apply: has the other ways, such as a test build. The Generations page goes back to an earlier version.")].join(" ");
}

function saveOnlyText(system) {
    if (system.kind === "home")
        return qsTr("Build and switch to this home as its user.");
    return system.kind === "darwin" ? qsTr("Build and switch to this host on the Mac.") : qsTr("Build and switch to this host on the NixOS machine.");
}

function endText(view) {
    return view.staged ? Helpers.fill(qsTr("%1 is still staged. Keep it for your next apply, or unstage it."), shownName(view)) : qsTr("The tour left nothing staged.");
}

// Why the tour cannot go on, or an empty text.
function waiting(system, loaded) {
    if (system.target_error.length > 0)
        return qsTr("The system could not be loaded. Look at the system settings.");
    if (!loaded)
        return Helpers.fill(qsTr("The options of %1 are still loading. The first time takes a few minutes."), system.host);
    return system.running ? Helpers.fill(qsTr("The tour waits for the running operation: %1"), Operations.describe(system.operation).doing) : "";
}

function hint(step, view) {
    const missing = view.system.warnings.some(warning => warning.id === "not-imported");

    if (step === "apply" && missing)
        return qsTr("Your configuration does not import the generated file yet. The Import step of the setup assistant shows the line to add.");
    return view.overflowed ? qsTr("The window is narrow, so the action is in the menu at the end of the toolbar.") : "";
}

// The key in the `tourAnchors` of a page, or an empty text.
function anchor(step, view) {
    switch (step) {
    case "find":
        return "search";
    case "read":
        return "value";
    case "stage":
        // Once it is staged, only the bar of the tour has something to press.
        return view.staged ? "" : view.typed ? "stage" : "edit";
    case "review":
        return view.previewed ? "file" : "preview";
    case "apply":
        return "apply";
    default:
        return "";
    }
}

// NixOS and nix-darwin have no option for btop, and nix-darwin has none for htop either.
function suggestion(app) {
    const home = "home-manager.users." + app.systemModel.home_user + ".programs.btop.enable";
    const wanted = [[app.optionModel, "options", "programs.btop.enable", "btop"], [app.homeModel, "home", home, "btop"], [app.optionModel, "options", "programs.htop.enable", "htop"]];

    for (const [model, section, name, query] of wanted) {
        const info = model.details(name);

        if (info.name !== undefined)
            return {
                name: name,
                section: section,
                query: query,
                set: info.userFiles.length > 0
            };
    }

    return null;
}

// Where a tour goes on that was left with `saved`.
function resumed(saved, target) {
    const started = names.includes(saved.step) && (saved.status === "running" || saved.status === "skipped");

    if (started && saved.target === target)
        return saved;

    return {
        step: started && saved.step !== "welcome" ? "find" : "welcome",
        option: "",
        specialisation: "",
        staged: false
    };
}

function spot(pages, key) {
    for (const page of pages) {
        const anchor = page.tourAnchors?.[key];

        if (anchor)
            return {
                page: page,
                anchor: anchor
            };
    }

    return null;
}

function isInside(item, holder) {
    for (let each = item; each; each = each.parent)
        if (each === holder)
            return true;
    return false;
}

function buttonOf(item, action) {
    for (const child of item?.children ?? []) {
        const found = child.action === action && child.visible && child.width > 0 ? child : buttonOf(child, action);

        if (found)
            return found;
    }

    return null;
}

// The part of `item` that shows, in the coordinates of `area`.
function shownPart(item, area) {
    let left = 0;
    let top = 0;
    let right = area.width;
    let bottom = area.height;

    for (let each = item; each; each = each.parent) {
        if (each !== item && !each.clip)
            continue;

        const place = each.mapToItem(area, 0, 0, each.width, each.height);
        left = Math.max(left, place.x);
        top = Math.max(top, place.y);
        right = Math.min(right, place.x + place.width);
        bottom = Math.min(bottom, place.y + place.height);
    }

    return item.visible && right > left && bottom > top ? Qt.rect(left, top, right - left, bottom - top) : null;
}
