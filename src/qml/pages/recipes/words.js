.pragma library
.import "../../main/helpers.js" as Helpers

// The scripts in `texts` hold these for the translators. crates/recipes writes them.
function translate(text) {
    return text.length > 0 ? qsTranslate("Recipes", text) : "";
}

function category(name) {
    switch (name) {
    case "apps":
        return qsTr("Apps");
    case "gaming":
        return qsTr("Gaming");
    case "laptop":
        return qsTr("Laptop");
    default:
        return name;
    }
}

function reason(missing) {
    switch (missing.kind) {
    case "option":
        return Helpers.fill(qsTr("Your version of NixOS or Home Manager has no option %1."), missing.name);
    case "package":
        return Helpers.fill(qsTr("Your version of nixpkgs has no package %1."), missing.name);
    case "no-battery":
        return qsTr("This computer has no battery.");
    case "unknown-battery":
        return qsTr("The name of the battery is only known on the computer that this configuration is for.");
    case "not-intel":
        return qsTr("The processor of this computer is not from Intel.");
    default:
        return missing.name;
    }
}

function choice(question, choice, home) {
    if (question.kind !== "who")
        return translate(choice.text);

    return choice.value === "home" ? Helpers.fill(qsTr("Only %1, through Home Manager"), home) : qsTr("Everyone on this computer");
}

function effect(name) {
    return name === "reboot" ? qsTr("Restart the computer.") : qsTr("Log out and in again.");
}

function matches(recipe, query) {
    const text = [translate(recipe.title), translate(recipe.summary), category(recipe.category), recipe.title, recipe.keywords].join(" ").toLowerCase();
    return query.toLowerCase().split(/\s+/).every(word => text.includes(word));
}
