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
    case "audio":
        return qsTr("Audio");
    case "backup":
        return qsTr("Backup");
    case "desktop":
        return qsTr("Desktop");
    case "development":
        return qsTr("Development");
    case "devices":
        return qsTr("Devices");
    case "gaming":
        return qsTr("Gaming");
    case "graphics":
        return qsTr("Graphics");
    case "language":
        return qsTr("Language");
    case "laptop":
        return qsTr("Laptop");
    case "networking":
        return qsTr("Networking");
    case "printing":
        return qsTr("Printing");
    case "security":
        return qsTr("Security");
    case "server":
        return qsTr("Server");
    case "system":
        return qsTr("System");
    case "terminal":
        return qsTr("Terminal");
    case "virtualisation":
        return qsTr("Virtualisation");
    default:
        return name.split("-").map(word => word.charAt(0).toUpperCase() + word.slice(1)).join(" ");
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
    case "no-laptop":
        return qsTr("This computer is not a laptop.");
    case "no-lid":
        return qsTr("This computer has no lid.");
    case "no-bluetooth":
        return qsTr("This computer has no Bluetooth.");
    case "no-wifi":
        return qsTr("This computer has no Wi-Fi.");
    case "no-uefi":
        return qsTr("This computer does not start with UEFI.");
    case "no-intel":
        return qsTr("The processor of this computer is not from Intel.");
    case "no-amd":
        return qsTr("The processor of this computer is not from AMD.");
    case "no-kvm":
        return qsTr("The processor cannot run virtual machines, or that is turned off in the firmware settings.");
    case "no-intel-graphics":
        return qsTr("This computer has no graphics chip from Intel.");
    case "no-amd-graphics":
        return qsTr("This computer has no graphics chip from AMD.");
    case "no-nvidia-graphics":
        return qsTr("This computer has no graphics chip from NVIDIA.");
    case "no-hybrid-graphics":
        return qsTr("This computer does not have a graphics chip from NVIDIA next to one from Intel or AMD.");
    case "no-btrfs":
        return qsTr("The home folders are not on a Btrfs file system.");
    case "no-zfs":
        return qsTr("The home folders are not on a ZFS file system.");
    case "no-snapshots":
        return qsTr("The home folders are not on a file system with snapshots, such as Btrfs or ZFS.");
    case "unknown-battery":
        return qsTr("The name of the battery is only known on the computer that this configuration is for.");
    case "unknown-hybrid-graphics":
        return qsTr("The addresses of the graphics chips are only known on the computer that this configuration is for.");
    default:
        return missing.name;
    }
}

// Why the recipe cannot be staged yet, or an empty text.
function blocker(info) {
    if (!info || info.missing !== null || info.stageable || info.done)
        return "";
    if (info.questions.some(question => question.problem !== null))
        return qsTr("Answer all questions first.");
    if (info.inputs.length > 0)
        return qsTr("Add the missing input first.");
    if (info.needs_user && info.user === null)
        return qsTr("Choose a user first.");
    if (!info.known)
        return qsTr("The present values are still being read.");
    if (info.refusals.length > 0)
        return qsTr("Change the answers first. The message below says why.");
    if (info.conflicts.some(conflict => !conflict.off))
        return qsTr("Turn off what does not work together with this recipe first.");

    const unfree = info.problems.find(problem => !problem.byHand);
    if (unfree)
        return Helpers.fill(qsTr("Allow %1 first."), unfree.attr);
    if ((info.rows ?? []).some(row => row.state === "expression"))
        return qsTr("A list has to be changed by hand first. See the result below.");
    if (info.steps.some(step => step.must && !step.ticked))
        return qsTr("Tick the required step below first.");
    return "";
}

// Why a typed answer cannot be used.
function problem(name) {
    switch (name) {
    case "empty":
        return qsTr("Fill this in to continue.");
    case "several-lines":
        return qsTr("This has to be a single line.");
    case "not-a-number":
        return qsTr("This is not a whole number.");
    case "out-of-range":
        return qsTr("This number is too small or too large.");
    case "not-a-path":
        return qsTr("Enter a full path, which starts with a slash.");
    case "not-a-public-key":
        return qsTr("This is not a public SSH key. A key starts with its type, for example ssh-ed25519.");
    case "private-key":
        return qsTr("This is a private key, which must stay secret. Enter the text of the file that ends in .pub.");
    case "not-a-domain":
        return qsTr("This is not a domain name. Enter only the name, without https:// in front of it.");
    case "not-an-email":
        return qsTr("This is not an email address.");
    case "not-a-word":
        return qsTr("Use only letters from A to Z, digits, hyphens and underscores.");
    case "not-a-time":
        return qsTr("Enter a time with hours and minutes, for example 02:00.");
    case "readable-by-all":
        return qsTr("Everyone who uses this computer could read this file. Choose one outside of your flake and of the Nix store.");
    case "no-such-secret":
        return qsTr("Your configuration has no such secret.");
    default:
        return name;
    }
}

function choice(question, choice, home) {
    if (question.kind === "secret" && choice.value.startsWith("sops:"))
        return Helpers.fill(qsTr("The secret %1 of sops-nix"), choice.value.slice(5));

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

// By category, with those that do not work at the end of theirs.
function sorted(recipes) {
    const keyed = recipes.map(recipe => ({
                recipe: recipe,
                category: category(recipe.category),
                missing: recipe.missing ? 1 : 0,
                title: translate(recipe.title)
            }));

    return keyed.sort((a, b) => a.category.localeCompare(b.category) || a.missing - b.missing || a.title.localeCompare(b.title)).map(entry => entry.recipe);
}

function categories(recipes) {
    const names = new Set(recipes.map(recipe => recipe.category));

    return [...names].map(name => ({
                value: name,
                label: category(name)
            })).sort((a, b) => a.label.localeCompare(b.label));
}
