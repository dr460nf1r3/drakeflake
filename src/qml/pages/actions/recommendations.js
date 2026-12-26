.pragma library

// Rust decides what is recommended (models/options/recommend.rs) and has a test for the keys.
function describe(item) {
    switch (item.key) {
    case "fix-docs":
        return {
            title: qsTranslate("ActionsPage", "Fix the documentation of %1 of your options").arg(item.count),
            text: qsTranslate("ActionsPage", "Their descriptions fail to evaluate, often because of the removed lib.mdDoc (use a plain string instead), so the option index is built the slow way, option by option. First ones: %1").arg(item.examples.join(", "))
        };
    case "manual":
        return {
            title: qsTranslate("ActionsPage", "Turn on the NixOS manual"),
            text: item.count > 0 ? qsTranslate("ActionsPage", "Adds man configuration.nix and nixos-help to your system. Fix the option documentation above first: until then the manual cannot be built and the rebuild fails.") : qsTranslate("ActionsPage", "Adds man configuration.nix and nixos-help to your system. Each rebuild renders the manual (a few seconds).")
        };
    case "nh":
        return {
            title: qsTranslate("ActionsPage", "Install nh"),
            text: qsTranslate("ActionsPage", "Review and apply, switching between generations and Cleanup use nh: it shows what changes before switching and asks first.")
        };
    case "optimise-schedule":
        return {
            title: qsTranslate("ActionsPage", "Deduplicate the Nix store regularly"),
            text: qsTranslate("ActionsPage", "Identical files in the store are stored once (hard links), on a schedule. Saves a lot of disk space.")
        };
    case "optimise":
        return {
            title: qsTranslate("ActionsPage", "Deduplicate the Nix store automatically"),
            text: qsTranslate("ActionsPage", "Identical files in the store are stored once (hard links). Saves a lot of disk space. Costs a little time when building.")
        };
    case "clean":
        return {
            title: qsTranslate("ActionsPage", "Clean up old generations automatically"),
            text: qsTranslate("ActionsPage", "Without it, every rebuild keeps its generation and the store keeps growing. nh's cleaner removes old ones weekly (it keeps the recent ones).")
        };
    case "gc":
        return {
            title: qsTranslate("ActionsPage", "Clean up old generations automatically"),
            text: qsTranslate("ActionsPage", "Without it, every rebuild keeps its generation and the store keeps growing. Nix's garbage collector then removes old ones on a schedule.")
        };
    case "direnv":
        return {
            title: qsTranslate("ActionsPage", "Load dev shells with direnv"),
            text: qsTranslate("ActionsPage", "Opens the dev shell of a project when you enter its folder in a terminal, once you have allowed that folder. Open a new terminal after the change.")
        };
    case "generations":
        return {
            title: qsTranslate("ActionsPage", "%1 system generations are kept").arg(item.count),
            text: qsTranslate("ActionsPage", "Old generations keep their packages on disk. Remove the old ones in Cleanup.")
        };
    case "home-generations":
        return {
            title: qsTranslate("ActionsPage", "%1 generations of your home are kept").arg(item.count),
            text: qsTranslate("ActionsPage", "Old generations keep their packages on disk. Remove the old ones in Cleanup.")
        };
    case "inputs":
        return {
            title: qsTranslate("ActionsPage", "nixpkgs is %1 days old").arg(item.count),
            text: qsTranslate("ActionsPage", "Updating brings security fixes and newer packages. Check your inputs.")
        };
    }
}
